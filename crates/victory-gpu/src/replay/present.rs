//! A window and a swap chain that present each replayed frame, for tools
//! that take a frame's work by its presents (Nsight Graphics' GPU Trace).

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D12::ID3D12CommandQueue;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Interface, Result, w};

/// A window that is shown and a swap chain that presents on the queue the
/// frame runs on. Nothing is drawn into it: the frame's lists are the work,
/// and a present marks where it ends.
pub(super) struct Presenter {
    chain: IDXGISwapChain3,
    hwnd: HWND,
}

impl Presenter {
    pub(super) fn new(
        queue: &ID3D12CommandQueue,
        width: u32,
        height: u32,
        title: &str,
    ) -> Result<Presenter> {
        // SAFETY: plain creation; the window lives until the presenter drops.
        unsafe {
            let title = HSTRING::from(title);
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                &title,
                WS_POPUP | WS_VISIBLE,
                0,
                0,
                width as i32,
                height as i32,
                None,
                None,
                None,
                None,
            )?;
            let factory: IDXGIFactory4 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))?;
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: width,
                Height: height,
                Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                ..Default::default()
            };
            let chain = factory
                .CreateSwapChainForHwnd(queue, hwnd, &desc, None, None)?
                .cast()?;
            Ok(Presenter { chain, hwnd })
        }
    }

    /// Waits for the next frame's turn and shows it.
    pub(super) fn present(&self) -> Result<()> {
        // SAFETY: a live swap chain.
        unsafe { self.chain.Present(1, DXGI_PRESENT(0)).ok() }
    }
}

impl Drop for Presenter {
    fn drop(&mut self) {
        // SAFETY: the window was made on this thread and is not used after.
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
