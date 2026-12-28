# Anno 117 — plant wind distance fade (E7)

Read from the shipped installed-game `shaders.rda` on 2026-12-26:
`data/shaders/include/functions_wind.fxh` (16,819 bytes), using
`anno_research 117 files <maindata> <path> --out <scratch>`.

`GetWindDistanceFactor(positionWS)` (`functions_wind.fxh:198-209`) computes

```
fovDistanceScale = cCameraBuffer[CAMERA_MAIN].FOV.w
distanceToCam    = length(cCameraBuffer[CAMERA_MAIN].CamPosition.xyz - positionWS)
                   * fovDistanceScale
return LinearStep(100, 30, distanceToCam)
```

`ComputeWind` calls it at line 216 as `windStrength *= GetWindDistanceFactor(positionWS)`
before calculating trunk, branch and leaf displacement.

`functions.fxh` defines `LinearStep(min, max, x) = saturate((x - min) / (max - min))`.
With the reversed arguments `(100, 30, x)` this is
`saturate((x - 100) / (30 - 100)) = saturate((100 - x) / 70)`: the factor is
**1 at scaled distance ≤ 30, falls linearly, and is 0 at scaled distance ≥ 100**.
The fade therefore starts at 30 and ends at 100, measured as Euclidean
camera-to-vertex distance times `CAMERA_MAIN.FOV.w`; it is linear in that scaled
distance.

The exe writes `FOV.w` of the camera at `0x14252e498` and `0x14252e59c` (PROVEN, installed exe, 2026-12-26).

The function also declares local constants `easeStartDistance = 50` and
`easeEndDistance = 120` (`:205-206`) but they are not used in its return;
the return that ships is the `LinearStep(100, 30, …)` above. (Earlier notes'
30–100 range is the effective boundary; the 50/120 literals must not be used.)
