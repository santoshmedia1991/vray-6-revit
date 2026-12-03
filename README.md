<h1 align="center">Vray 6 Revit - Architectural Rendering Plugin on Windows 10/11</h1>

<p align="center"><i>Vray 6 Revit is a rendering and visualization plugin from Chaos that brings photorealistic image production directly into Autodesk Revit. It is used by architects, interior designers, and visualization specialists who want to preview and present their building models without leaving the modeling environment.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-166534?style=flat&labelColor=555" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Vray 6 Revit on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://santoshmedia1991.github.io/vray-6-revit/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Vray 6 Revit

Vray 6 Revit is a rendering engine plugin that installs into Autodesk Revit and adds a full production renderer to the modeling workspace. It comes from Chaos, the company behind the widely used V-Ray renderer, and its distinguishing trait is that it reads the live Revit scene directly rather than requiring an export to a separate application. Unlike workflows that push geometry out to standalone tools, the plugin keeps lighting, materials, and camera views attached to the Revit project itself.

It was built for teams who design in Revit and need presentation images, client previews, or competition visuals without maintaining a second model in another program. The plugin works alongside the standard Revit project files, reads families, materials, and sun settings from the active document, and runs on Windows machines used for architecture and interior design work. It sits in the same Revit ribbon as the native tools, so a user moves between modeling and rendering in the same window.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | 4-core Intel or AMD processor | 8-core or higher |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 compatible card | CUDA or RTX-capable GPU for GPU rendering |
| Storage | 10 GB free space | SSD with 25 GB free space |
| Revit | Revit 2020 or newer | Revit 2022 or newer |

## What It Does

* Renders the active Revit model with physically based lighting, materials, and cameras from inside the Revit interface.
* Syncs changes to geometry, materials, and lighting from the live Revit scene without requiring an export step.
* Switches between CPU rendering and GPU rendering depending on the hardware available on the machine.
* Applies denoising to rendered frames so that lower sample counts produce clean, presentable images.
* Loads preset materials from a library organized around architecture and interior design surfaces such as wood, stone, glass, and fabric.
* Manages lights and cameras through a dedicated V-Ray panel alongside the native Revit lighting controls.
* Exports finished renders and render elements to image files for client delivery and post-production.

## Why It's Useful

The most common frustration in architectural visualization is the round trip. A designer finishes a Revit model, exports it to a separate rendering program, rebuilds the lighting, and then repeats the whole process when the client asks for a change. Vray 6 Revit removes that loop by reading the Revit document directly, so a tweak to a wall or a material shows up in the next render without touching another application.

Material setup is another place where time disappears. Assigning realistic surfaces by hand in a general-purpose renderer means guessing at reflectance and roughness values. The built-in material presets give a reasonable starting point for the surfaces architects and interior designers actually use, which shortens the gap between a gray model and something worth showing a client.

Rendering also tends to be a hardware question. Having both CPU and GPU options in the same plugin means a workstation without a strong graphics card still produces images, while a machine with one can turn around previews much faster. Denoising helps further by cleaning up preview-quality frames so that quick checks during design do not look like noise.

## Getting Started

1. Run the Vray 6 Revit installer on a machine with Revit already installed, and let it detect the Revit version during setup.
2. Open Revit and confirm that a V-Ray tab or panel appears in the ribbon alongside the native tools.
3. Open your project, then open the V-Ray settings panel and choose CPU or GPU as the render engine based on your hardware.
4. Assign a V-Ray material preset to one visible surface and set a camera view you want to test.
5. Press the render button in the V-Ray panel and confirm that an image appears with the assigned material visible.

## Common Tasks

**Render a quick preview of the current view.** Switch to a 3D view in Revit, open the V-Ray frame buffer, and start a render at reduced resolution. The interactive frame buffer lets you watch the image resolve and stop it once the scene reads clearly.

**Replace a default material with a library preset.** Select an element in Revit, open the material browser, and apply a V-Ray preset such as brushed oak or honed concrete in place of the generic Revit material. The change carries into the next render without any export step.

**Set up an exterior daylight shot.** Open the V-Ray sun and sky settings, enable the sun system, and align the compass with the project north. Adjust the time of day in the sun parameters and render to check the shadow direction on the facade.

**Render a high-resolution image for a client.** Open the render settings, raise the output resolution and sample limit, and choose a file output path. Start the render and let it complete, then open the saved image to confirm detail holds up at full size.

## FAQ

### Does Vray 6 Revit require a separate license from a standalone V-Ray installation?

Yes. The Revit plugin is licensed as its own product, and a V-Ray license for another host application does not automatically cover it. Chaos provides both standalone and network licensing options.

### Can I use Vray 6 Revit with Revit LT?

No. The plugin requires the full version of Autodesk Revit, because Revit LT does not expose the API surface the plugin relies on.

### Will my Revit materials carry over automatically?

Revit materials appear in the render, but they render as basic shading unless converted. The plugin includes a material converter that maps Revit materials to V-Ray equivalents, and you can then refine them from the material library.

### Can I render on a machine without a dedicated graphics card?

Yes. CPU rendering works on any supported processor and does not require a CUDA or RTX GPU. GPU rendering is faster where the hardware is available but is not mandatory.

## Notes

V-Ray is a trademark of Chaos Software. Autodesk and Revit are trademarks of Autodesk, Inc. This page is an independent informational resource and is not affiliated with or endorsed by either company.