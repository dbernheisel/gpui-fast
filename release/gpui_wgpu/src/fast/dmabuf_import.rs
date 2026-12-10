// Modified by Longbridge for gpui-fast.
//! Lets an application import DMABUFs on GPUI's device.
//!
//! A producer that hands frames over as Linux DMABUFs, such as libghostty's
//! terminal renderer, can be drawn without a CPU copy: the application imports
//! each buffer as a wgpu texture on the device that draws the window (through
//! wgpu-hal's Vulkan `texture_from_dmabuf_fd`) and paints it through a
//! `WgpuDynamicTexture`. Vulkan only allows that import on a device created
//! with the external-memory DMABUF extension, which wgpu enables when the
//! device requests `VULKAN_EXTERNAL_MEMORY_DMA_BUF`. GPUI's device asks for it
//! whenever the adapter offers it; on any other adapter (Metal, GL, a Vulkan
//! driver without the extension, the browser) it asks for nothing more, so the
//! device is created as before.

/// The features `WgpuContext::create_device` adds to its request so that
/// applications can import DMABUFs on the device: none unless the adapter
/// offers `VULKAN_EXTERNAL_MEMORY_DMA_BUF`.
pub(crate) fn import_features(adapter: &wgpu::Adapter) -> wgpu::Features {
    adapter.features() & wgpu::Features::VULKAN_EXTERNAL_MEMORY_DMA_BUF
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use crate::WgpuContext;

    /// GPUI's device has DMABUF import exactly when its adapter offers it.
    /// Run with `--nocapture` to see what the machine's adapter reports.
    #[test]
    fn device_enables_dmabuf_import_when_the_adapter_offers_it() {
        let (context, _) = WgpuContext::new_headless().expect("GPU required");
        let dmabuf = wgpu::Features::VULKAN_EXTERNAL_MEMORY_DMA_BUF;
        let offered = context.adapter.features().contains(dmabuf);
        let enabled = context.device.features().contains(dmabuf);
        println!(
            "adapter {:?} ({:?}): VULKAN_EXTERNAL_MEMORY_DMA_BUF offered={offered} enabled={enabled}",
            context.adapter.get_info().name,
            context.adapter.get_info().backend,
        );
        assert_eq!(enabled, offered);
    }
}
