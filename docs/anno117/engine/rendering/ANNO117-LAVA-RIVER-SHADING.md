# Anno 117 — lava river PbrLighting (E16)

Read on 2026-12-26 from the shipped 117 `shaders.rda`:
`data/shaders/fx/water_inland_water.fx` (86,455 bytes) and
`data/shaders/include/functions_lighting_base.fxh` (60,865 bytes), extracted with
`anno_research 117 files <maindata> <path> --out <scratch>`. This extends the
existing lava-river findings in `docs/shared/fixes/particles-and-effects.md`
(technique and draw are already recorded there).

## Result

The pass is the **`LavaRiverDefault`** technique (`water_inland_water.fx:2161`): **[Job 247, confirmed 2026-12-31 in shipped extracted file `water_inland_water.fx` (86,455 B): technique at line 2161 uses vsRiver/hsRiverLava/dsRiverLava/psRiverLava; flow/height/displacement formulas in `docs/shared/fixes/rendering-and-materials.md` Job 247]**
vertex `vsRiver`, hull `hsRiverLava`, domain `dsRiverLava`, pixel
**`psRiverLava`**, render target `RTT_DEFAULT`.

`psRiverLava` computes a hot emission (`lavaLit`, line 1499) and a rock-lit colour
with `float3 rockLit = PbrLighting(brdfInput);` (line 1514). The final colour is
`litResult = lerp(lavaLit, rockLit, lavaFac)` (line 1517). Therefore the PBR
lights, shadows and sky only affect the rock fraction `lavaFac`; pure lava is
emission.

`brdfInput.Flags` is set at line 1504 to exactly:

```
BRDF_FLAG_DISABLE_UNDISCOVERED | BRDF_FLAG_DISABLE_AO |
BRDF_FLAG_DISABLE_REFLECTIONS | BRDF_FLAG_DISABLE_GI |
BRDF_FLAG_DISABLE_SPEC_ON_ZERO_GLOSS
```

It does **not** set `BRDF_FLAG_DISABLE_SHADOW` or
`BRDF_FLAG_DISABLE_CLUSTERED_SHADING`. The switches below were checked again on 2026-12-26
against the whole shipped shader folder; the first version of this page had the shadows and the
area lights as on.

- **Shadows: none (PROVEN in the source).** `SampleShadowMap` only looks into the sun's map inside
  `#if defined(BRDF_SHADOW)` (`functions_lighting_base.fxh:1547`). `water_inland_water.fx` does not
  define `BRDF_SHADOW`, and the only include that does, `terrain.fxh:189`, is not included by it, so
  the function returns 1. `psShadow2Obj` earlier in `psRiverLava` (`shadowFinal`) is not used for
  the colour. The shadows of the screen are off too: `SampleScreenSpaceShadows` returns 1 when
  `BRDF_FLAG_DISABLE_AO` is set.
- **Point and spot lights: on.** `DISABLE_CLUSTERED_SHADING` is not defined and the flag is absent.
  They throw no shadow (`ENABLE_LOCAL_SHADOWS` is defined nowhere in the shipped source).
- **Area lights: none.** The body of `GetAreaLighting` stands in `#ifdef ENABLE_AREA_LIGHT`
  (`:702`), which is defined nowhere in the shipped source.
- **Sky cube: on for the ambient specular term.** `PbrLighting` computes ambient
  lighting at `:242`, which calls `SampleSpecular` and unconditionally starts
  with `envMap = GetAmbientLightSpecular(reflDir, mipLevel).rgb` at `:653`.
  Only the later SSR/ray-traced-reflection lookup is gated by
  `BRDF_FLAG_DISABLE_REFLECTIONS`; the prefiltered sky-cube ambient specular is
  still used. The flag at line 1504 therefore disables SSR/RT reflections, not
  the sky cube.
- Other flags in the set switch off undiscovered tint, GTAO input, RT GI and
  specular on zero gloss; they do not switch off the three light paths above.
- The normal and gloss given to PbrLighting are the lava shader's synthetic ones
  at lines 1511-1512: normal
  `normalize(-noiseGrad.x, 1/(0.001+cLavaNormalStrength), -noiseGrad.z)`, and
  gloss `permanentLava ? 0.05 : lerp(cLavaGloss, cLavaStoneGloss, lavaFac)`.
  Albedo is `permanentLava ? 0.001 : cLavaStoneAlbedo`, metallic 0, glow 0.

## In the viewer (2026-12-26)

`rust/render/src/lava.rs` with `lava_light.glsl` and `lava_lit.glsl`: the sun without a shadow, the
sky's light, the sky's cube with the table of what comes back, point and spot lights of the model
(the volcano has 4 lamps). No area lights and no shadows, as in the source.
CLOSE: the cube itself (`ANNO117-SKY-CUBE.md`).

## Not proved here

The exact compiled variant defines of `psRiverLava` were not read from the `.fxo`;
the shader source itself uses a clustered-light block and the flags above. The
CPU pass caller and whether a pushed shadow slot is filled for lava were not
followed in this round.
