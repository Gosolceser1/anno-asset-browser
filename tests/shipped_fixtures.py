"""Stand-in game data for tests of the runtime readers.

The app types no engine values: shader constants, material defaults and the
ambient wind come from the installed game. These excerpts hold the shipped
declarations those readers parse (file and line as read from both installs on
2026-12-20), so the tests run without a game.
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import material_params  # noqa: E402
import plant_wind_117  # noqa: E402
import plant_wind_1800  # noqa: E402
import session_winds  # noqa: E402
import shader_sources  # noqa: E402
import weather  # noqa: E402

# <WindStrength> of 1800 local/moderate_01.xml and 117 amb_roman_01.xml.
WIND_STRENGTH = 1.111

_INCLUDE = "data/shaders/include/"
_COMMON_SOURCES = {
    # 1800 :107 / :613-615, 117 :143 / :1014-1016
    _INCLUDE + "functions.fxh": (
        "float  GammaToLinear(float  x)\t\t\t{ return AbsPow(x, 2.2); }\n"
        "float FixBC7GlowArtifacts(float glow)\n{\n\tconst float threshold = 0.35;\n}\n"),
    # 1800 :99, 117 :211
    _INCLUDE + "functions_pbr.fxh": "aoFactor = metallicSample.a;\n",
}
SOURCES = {
    "1800": {
        **_COMMON_SOURCES,
        # :356-360, :407
        _INCLUDE + "functions_pbr_lighting.fxh": (
            "float3 EnvIrradiance(float3 dir)\n{\n\treturn float3(0.30, 0.37, 0.40);\n}\n"
            "\troughness = max(0.01, roughness);\n"),
        _INCLUDE + "model_materials.fxh": "#define ALPHA_REF\t0.3\n",  # :39
        "data/shaders/fx/model_pbr.fx": "#define USE_ALPHA_REF\n#define DISABLE_GLOSS_FACTOR\n",
        "data/shaders/fx/prop_simple_pbr.fx": (
            "#define USE_ALPHA_REF\n#define DISABLE_GLOSS_FACTOR\n"),
        "data/shaders/fx/cloth.fx": "gloss *= cGlossinessFactor;\n",
    },
    "117": {
        **_COMMON_SOURCES,
        _INCLUDE + "functions_pbr_lighting.fxh": "\troughness = max(0.01, roughness);\n",  # :360
    },
}

# Declared defaults of the shipped 117 model_common/_plant/_water.fxm.
SCHEMA_117 = material_params.parse_fxm("""
material ModelCommon { section Common {
    color cEmissiveColor { default = color(2.0) }
    float cHeightmapLowestPoint { default = 0.4 }
    float cHeightmapHighestPoint { default = 1.0 }
    float cMaterialBlendModifier { default = 0.0 }
    float cWindColorBoost { default = 3.0 }
} }
material ModelPlant { section Wind {
    float cGlobalWindHeightExponent { default = 1.5 }
    float cGlobalWindMoveDistance { default = 0.2 }
    float cGlobalWindFrequency { default = 0.2 }
    float cGlobalWindDirectionalAdherence { default = 0.5 }
    float cBranchWindMoveDistance { default = 0.03 }
    float cLeafRipplesFrequency { default = 1.0 }
    float cLeafRipplesMoveDistance { default = 0.2 }
    float cMoveFrequency { default = 5.0 }
    float cMoveAmount { default = 0.4 }
    float cPlantAOIntensity { default = 1.0 }
    float cPlantAoOnAlbedo { default = 0.0 }
} }
""")
# Template defaults of the shipped 1800 model_water.fx.
SCHEMA_1800_WATER = material_params.parse_fxm("""
material ModelWater { section Common {
    float cBaseReflectivity { default = 0.6 }
    float cWaterDepth { default = 0.6 }
    float cFlowSpeed { default = 0.25 }
    define FLOW_MAP_ENABLED { type = bool, default = false }
} }
""")
# Shipped 1800 effect templates (excerpts): the only PRP keys the engine reads.
PROP_PLANT_TEMPLATE = {
    "cDiffuseColor.r": "1.0", "cAlphaRef": "0.3", "FARM_FIELD_WIND": "0",
    "cWindColorBoost": "3.0", "PROP_TINT_ENABLED": "0", "cPropTintTiling": "1.0",
    "cUseTerrainTinting": "0"}
PROP_SIMPLE_PBR = "data/shaders/fx/prop_simple_pbr.fx"
SCHEMA_1800_PROPS = material_params.parse_fxm("")
SCHEMA_1800_PROPS.effect_templates[PROP_SIMPLE_PBR] = {
    "METALLIC_TEX_ENABLED": "0", "DIFFUSE_ENABLED": "0", "NORMAL_ENABLED": "0",
    "GLOW_ENABLED": "1", "FORCE_ALPHA_BLEND": "0"}


def install_sources(test, game="1800"):
    """Serve *game*'s shader excerpts for one TestCase (or test class)."""
    sources = SOURCES[game]
    shader_sources.install(lambda path: sources.get(path, ""), lambda: (game, "fixture"),
                           entries=dict.fromkeys(sources), game=game)
    _cleanup(test, shader_sources.uninstall)


def ambient_wind(test, strength=WIND_STRENGTH):
    """Record the ambient documents' wind for one TestCase (or test class)."""
    for module in (plant_wind_117, plant_wind_1800):
        for game in ("117", "1800"):
            _cleanup(test, module.set_ambient_wind, game, module.ambient_wind_strength(game))
            module.set_ambient_wind(game, strength)
    for wind in session_winds.WINDS.values():       # not the run's random heading
        _cleanup(test, wind.use, wind.weather)
        wind.use(weather.Even(wind.constructed))


def plant_record_117(**fields):
    """A 117 plant's CFG record with the shipped schema defaults filled in."""
    return plant_wind_117.cfg_record(fields, lambda chunk, name: chunk.get(name), SCHEMA_117)


def _cleanup(test, function, *args):
    add = test.addClassCleanup if isinstance(test, type) else test.addCleanup
    add(function, *args)
