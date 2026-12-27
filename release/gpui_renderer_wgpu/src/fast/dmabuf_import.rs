// Modified by Longbridge for gpui-fast.
//! GPUI's device lets an application import DMABUFs on it.
//!
//! A producer that hands frames over as Linux DMABUFs, such as libghostty's
//! terminal renderer, can be drawn without a CPU copy: the application imports
//! each buffer as a wgpu texture on the device that draws the window (through
//! wgpu-hal's Vulkan `texture_from_dmabuf_fd`) and paints it through a
//! `WgpuDynamicTexture`. Vulkan only allows that import on a device created
//! with the external-memory extensions. wgpu 30 enabled them for a device that
//! requested `VULKAN_EXTERNAL_MEMORY_DMA_BUF`; wgpu 31 has no such feature and
//! enables them on every device whose driver offers them, so nothing is
//! requested here and this module only checks that it stays so.

use crate::WgpuContext;

/// GPUI's device has each extension an import needs exactly when its adapter
/// offers it. Run with `--nocapture` to see what the machine's adapter reports.
#[test]
fn device_enables_dmabuf_import_when_the_adapter_offers_it() {
    let (context, _) = WgpuContext::new_headless().expect("GPU required");
    let info = context.adapter.get_info();
    // SAFETY: neither handle is used to destroy or change what it names.
    let (adapter, device) = unsafe {
        (
            context.adapter.as_hal::<wgpu::hal::api::Vulkan>(),
            context.device.as_hal::<wgpu::hal::api::Vulkan>(),
        )
    };
    let (Some(adapter), Some(device)) = (adapter, device) else {
        println!("adapter {:?} ({:?}) isn't Vulkan", info.name, info.backend);
        return;
    };
    for extension in [
        c"VK_KHR_external_memory_fd",
        c"VK_EXT_external_memory_dma_buf",
        c"VK_EXT_image_drm_format_modifier",
    ] {
        let offered = adapter
            .physical_device_capabilities()
            .supports_extension(extension);
        let enabled = device.enabled_device_extensions().contains(&extension);
        println!(
            "adapter {:?}: {extension:?} offered={offered} enabled={enabled}",
            info.name
        );
        assert_eq!(enabled, offered, "{extension:?}");
    }
}
