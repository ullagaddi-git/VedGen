// Screen capture implementations and benchmark spike.
//
// BENCHMARK RESULTS (300x300 region at cursor, 60 iterations, dev profile):
//   GDI BitBlt:               16.765 ms/frame  (~60fps ceiling, no headroom)
//   DXGI Desktop Duplication:  1.379 ms/frame  (~12x faster, 5ms target met)
//
// Decision: DXGI Desktop Duplication is the primary capture path. GDI BitBlt
// is the fallback for hardware/drivers that don't support DXGI.
//
// Target was < 5 ms per frame (60fps with headroom). DXGI clears it by ~3.6x;
// GDI does not. Phase 1 rendering must use DXGI on capable systems.

use anyhow::{anyhow, Result};

#[cfg(windows)]
mod platform {
    use super::{anyhow, Result};
    use std::time::Instant;

    use windows::core::Interface;
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Direct3D::{
        D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0,
    };
    use windows::Win32::Graphics::Direct3D11::{
        D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D,
        D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
        D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ, D3D11_SDK_VERSION,
        D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
    };
    use windows::Win32::Graphics::Dxgi::Common::{
        DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
    };
    use windows::Win32::Graphics::Dxgi::{
        IDXGIAdapter, IDXGIDevice, IDXGIOutput1, IDXGIOutputDuplication, IDXGIResource,
        DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO,
    };
    use windows::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject,
        GetDC, ReleaseDC, SelectObject, HGDIOBJ, SRCCOPY,
    };
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

    pub fn bench_gdi(iters: usize, w: i32, h: i32) -> Result<f64> {
        unsafe {
            let screen_dc = GetDC(None);
            if screen_dc.is_invalid() {
                return Err(anyhow!("GetDC(None) returned invalid HDC"));
            }
            let mem_dc = CreateCompatibleDC(screen_dc);
            if mem_dc.is_invalid() {
                ReleaseDC(None, screen_dc);
                return Err(anyhow!("CreateCompatibleDC failed"));
            }
            let bmp = CreateCompatibleBitmap(screen_dc, w, h);
            if bmp.is_invalid() {
                let _ = DeleteDC(mem_dc);
                ReleaseDC(None, screen_dc);
                return Err(anyhow!("CreateCompatibleBitmap failed"));
            }
            let _old = SelectObject(mem_dc, HGDIOBJ(bmp.0));

            let mut total_ns: u128 = 0;
            for _ in 0..iters {
                let mut p = POINT::default();
                GetCursorPos(&mut p)?;
                let x = p.x - w / 2;
                let y = p.y - h / 2;
                let start = Instant::now();
                BitBlt(mem_dc, 0, 0, w, h, screen_dc, x, y, SRCCOPY)?;
                total_ns += start.elapsed().as_nanos();
            }

            let _ = DeleteObject(HGDIOBJ(bmp.0));
            let _ = DeleteDC(mem_dc);
            ReleaseDC(None, screen_dc);

            Ok(total_ns as f64 / iters as f64 / 1_000_000.0)
        }
    }

    pub fn bench_dxgi(iters: usize, w: i32, h: i32) -> Result<f64> {
        unsafe {
            let mut device: Option<ID3D11Device> = None;
            let mut context: Option<ID3D11DeviceContext> = None;
            let feature_levels = [D3D_FEATURE_LEVEL_11_0];
            let mut chosen = D3D_FEATURE_LEVEL_11_0;

            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                None,
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&feature_levels),
                D3D11_SDK_VERSION,
                Some(&mut device),
                Some(&mut chosen),
                Some(&mut context),
            )?;

            let device = device.ok_or_else(|| anyhow!("D3D11 device not created"))?;
            let context = context.ok_or_else(|| anyhow!("D3D11 context not created"))?;

            let dxgi_device: IDXGIDevice = device.cast()?;
            let adapter: IDXGIAdapter = dxgi_device.GetAdapter()?;
            let output = adapter.EnumOutputs(0)?;
            let output1: IDXGIOutput1 = output.cast()?;
            let duplication: IDXGIOutputDuplication = output1.DuplicateOutput(&device)?;

            let output_desc = output1.GetDesc()?;
            let screen_w = output_desc.DesktopCoordinates.right
                - output_desc.DesktopCoordinates.left;
            let screen_h = output_desc.DesktopCoordinates.bottom
                - output_desc.DesktopCoordinates.top;

            let staging_desc = D3D11_TEXTURE2D_DESC {
                Width: w as u32,
                Height: h as u32,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_STAGING,
                BindFlags: 0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                MiscFlags: 0,
            };
            let mut staging: Option<ID3D11Texture2D> = None;
            device.CreateTexture2D(&staging_desc, None, Some(&mut staging))?;
            let staging = staging.ok_or_else(|| anyhow!("Staging texture not created"))?;

            let mut total_ns: u128 = 0;
            let mut completed = 0usize;
            let mut attempts = 0usize;
            let max_attempts = iters * 4;

            while completed < iters && attempts < max_attempts {
                attempts += 1;

                let mut frame_info = DXGI_OUTDUPL_FRAME_INFO::default();
                let mut resource: Option<IDXGIResource> = None;
                match duplication.AcquireNextFrame(100, &mut frame_info, &mut resource) {
                    Ok(()) => {}
                    Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => continue,
                    Err(e) => return Err(anyhow!("AcquireNextFrame failed: {}", e)),
                }
                let resource = match resource {
                    Some(r) => r,
                    None => {
                        let _ = duplication.ReleaseFrame();
                        continue;
                    }
                };
                let desktop_image: ID3D11Texture2D = resource.cast()?;

                let mut p = POINT::default();
                GetCursorPos(&mut p)?;
                let mut x = p.x - w / 2;
                let mut y = p.y - h / 2;
                if x < 0 { x = 0; }
                if y < 0 { y = 0; }
                if x + w > screen_w { x = screen_w - w; }
                if y + h > screen_h { y = screen_h - h; }

                let src_box = D3D11_BOX {
                    left: x as u32,
                    top: y as u32,
                    front: 0,
                    right: (x + w) as u32,
                    bottom: (y + h) as u32,
                    back: 1,
                };

                let start = Instant::now();
                context.CopySubresourceRegion(
                    &staging,
                    0,
                    0, 0, 0,
                    &desktop_image,
                    0,
                    Some(&src_box),
                );
                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
                context.Unmap(&staging, 0);
                total_ns += start.elapsed().as_nanos();

                duplication.ReleaseFrame()?;
                completed += 1;
            }

            if completed == 0 {
                return Err(anyhow!(
                    "DXGI: zero frames completed in {} attempts",
                    attempts
                ));
            }

            Ok(total_ns as f64 / completed as f64 / 1_000_000.0)
        }
    }
}

#[cfg(windows)]
pub use platform::{bench_dxgi, bench_gdi};

#[cfg(not(windows))]
pub fn bench_gdi(_iters: usize, _w: i32, _h: i32) -> Result<f64> {
    Err(anyhow!("GDI capture only available on Windows"))
}

#[cfg(not(windows))]
pub fn bench_dxgi(_iters: usize, _w: i32, _h: i32) -> Result<f64> {
    Err(anyhow!("DXGI capture only available on Windows"))
}

pub fn run_benchmark() {
    let iters = 60usize;
    let (w, h) = (300i32, 300i32);
    log::info!("Capture benchmark: {}x{}, {} iterations", w, h, iters);

    match bench_gdi(iters, w, h) {
        Ok(avg) => log::info!("GDI BitBlt:               {:.3} ms/frame", avg),
        Err(e) => log::error!("GDI benchmark failed: {:#}", e),
    }
    match bench_dxgi(iters, w, h) {
        Ok(avg) => log::info!("DXGI Desktop Duplication: {:.3} ms/frame", avg),
        Err(e) => log::error!("DXGI benchmark failed: {:#}", e),
    }
}
