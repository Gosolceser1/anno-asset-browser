from .game_rules import color_gamma


class ShaderTemplate:
    def __init__(self, anno_shader):
        self.anno_shader = anno_shader
        self.inputs = self.add_shader_node(self.anno_shader, "NodeGroupInput", 
                                        position = (0, 0), 
                                    ).outputs

        self.bdsf = self.add_shader_node(self.anno_shader, "ShaderNodeBsdfPrincipled", 
                                        position = (4, 0), 
                                        default_inputs = {
                                            "Alpha": 1.0,
                                            "Emission Strength" : 0.0
                                        },
                                    )

        self.outputs = self.add_shader_node(self.anno_shader, "NodeGroupOutput", 
                                position = (5, 0), 
                                inputs = {
                                    "Shader" : self.bdsf.outputs["BSDF"]
                                },
                            )

    def direct_link(self, input_key, bdsf_key):
        self.anno_shader.links.new(self.bdsf.inputs[bdsf_key], self.inputs[input_key])

    def add_diffuse(self, diffuse_key, diffuse_multiplier_key):
        # Mixes Diffuse and cDiffuse
        mix_c_diffuse = self.add_shader_node(self.anno_shader, "ShaderNodeMixRGB",
                                        position = (1, 4),
                                        default_inputs = {
                                            0 : 1.0,
                                        },
                                        inputs = {
                                            "Color1" : self._linear(self.inputs[diffuse_multiplier_key], (0.5, 4)),
                                            "Color2" : self.inputs[diffuse_key],
                                        },
                                        blend_type = "MULTIPLY",
                                    )

        final_diffuse = self.add_shader_node(self.anno_shader, "ShaderNodeMixRGB",
                                    position = (2, 3),
                                    default_inputs = {
                                        "Color2" : (1.0, 1.0, 1.0, 1.0),
                                        "Fac" : 1.0
                                    },
                                    inputs = {
                                        "Color1" : mix_c_diffuse.outputs["Color"],
                                    },
                                    blend_type = "MULTIPLY",
                                )
        self.anno_shader.links.new(self.bdsf.inputs["Base Color"], final_diffuse.outputs["Color"])
        self.anno_shader.links.new(self.bdsf.inputs["Alpha"], self.inputs["Alpha"])
        return final_diffuse 

    def add_dye(self, diffuse):
        dye_mask = self.add_shader_node(self.anno_shader, "ShaderNodeRGBToBW",
                                    position = (1, 3),
                                    inputs = {
                                        "Color" : self.inputs["cDyeMask"],
                                    },
                    )
        
        self.anno_shader.links.new(diffuse.inputs["Fac"], dye_mask.outputs["Val"])
        return dye_mask

    def add_multi_dye(self, diffuse, tint_keys):
        """117 MULTI_DYE: scale the albedo by one tint per cDyeMask channel.

        Each tint input is a linear multiplier (1.0 = unchanged) the importer
        sets from the material's palette; mask channel 0 keeps the diffuse.
        """
        mask = self.add_shader_node(self.anno_shader, "ShaderNodeSeparateColor",
                                    position = (2, 5),
                                    inputs = {
                                        "Color" : self.inputs["cDyeMask"],
                                    },
                    )
        result = diffuse.outputs["Color"]
        for index, (channel, key) in enumerate(zip(("Red", "Green"), tint_keys)):
            tint = self.add_shader_node(self.anno_shader, "ShaderNodeMixRGB",
                                        position = (2.5, 5 + index * 0.5),
                                        blend_type = "MIX",
                                        default_inputs = {
                                            "Color1" : (1.0, 1.0, 1.0, 1.0),
                                        },
                                        inputs = {
                                            "Fac" : mask.outputs[channel],
                                            "Color2" : self.inputs[key],
                                        },
                        )
            scaled = self.add_shader_node(self.anno_shader, "ShaderNodeMixRGB",
                                          position = (3, 5 + index * 0.5),
                                          blend_type = "MULTIPLY",
                                          default_inputs = {
                                              "Fac" : 1.0,
                                          },
                                          inputs = {
                                              "Color1" : result,
                                              "Color2" : tint.outputs["Color"],
                                          },
                        )
            result = scaled.outputs["Color"]
        self.anno_shader.links.new(self.bdsf.inputs["Base Color"], result)
        return result

    def add_normal(self, normal_key, add_height = False, height_strength = 0.5):
        # height_strength 0 keeps the height map wired (for export) but unused:
        # the game bends no normal by it, only the texture coordinates (parallax).
        # Anno normal maps store tangent-space XY in RG biased 0..1, while B
        # is the day glow mask and A the glossiness (model_common.fxh:433:
        # normalTS.xy = 2.0 * normalSample.xy - 1.0;
        # normalTS.z = sqrt(1.0 - saturate(dot(normalTS.xy, normalTS.xy)))).
        # Blender's Normal Map node expects a standard 0..1 encoded XYZ normal,
        # so unbias X/Y, rebuild Z, encode it back to 0..1 and run at the
        # engine's full normal-map strength (1.0). Squaring the biased R/G
        # without unbiasing gave a too-small or negative Z, and the old 0.5
        # strength halved the detail again; surfaces rendered flat and soft.
        separate_normal = self.add_shader_node(self.anno_shader, "ShaderNodeSeparateColor",
                                        position = (1, 2),
                                        inputs = {
                                            "Color" : self.inputs[normal_key],
                                        },
                                    )
        normal_x = self.add_shader_node(self.anno_shader, "ShaderNodeMath",
                                        position = (1.5, 1.5),
                                        operation = "MULTIPLY_ADD",
                                        name = "NormalUnbiasX",
                                        inputs = {
                                            0 : separate_normal.outputs["Red"],
                                        },
                                        default_inputs = {
                                            1 : 2.0,
                                            2 : -1.0,
                                        },
                                    )
        normal_y = self.add_shader_node(self.anno_shader, "ShaderNodeMath",
                                        position = (1.5, 2.5),
                                        operation = "MULTIPLY_ADD",
                                        name = "NormalUnbiasY",
                                        inputs = {
                                            0 : separate_normal.outputs["Green"],
                                        },
                                        default_inputs = {
                                            1 : 2.0,
                                            2 : -1.0,
                                        },
                                    )
        square_x = self.add_shader_node(self.anno_shader, "ShaderNodeMath",
                                        position = (2, 1.5),
                                        operation = "MULTIPLY",
                                        inputs = {
                                            0 : normal_x.outputs["Value"],
                                            1 : normal_x.outputs["Value"],
                                        },
                                    )
        square_y = self.add_shader_node(self.anno_shader, "ShaderNodeMath",
                                        position = (2, 2.5),
                                        operation = "MULTIPLY",
                                        inputs = {
                                            0 : normal_y.outputs["Value"],
                                            1 : normal_y.outputs["Value"],
                                        },
                                    )
        add_squares = self.add_shader_node(self.anno_shader, "ShaderNodeMath",
                                        position = (2.5, 2),
                                        operation = "ADD",
                                        inputs = {
                                            0 : square_x.outputs["Value"],
                                            1 : square_y.outputs["Value"],
                                        },
                                    )
        inverted_add_squares = self.add_shader_node(self.anno_shader, "ShaderNodeMath",
                                        position = (3, 2),
                                        operation = "SUBTRACT",
                                        inputs = {
                                            1 : add_squares.outputs["Value"],
                                        },
                                        default_inputs = {
                                            0 : 1.0
                                        },
                                    )
        # saturate(): a compressed normal can have x^2 + y^2 > 1.
        clamped_squares = self.add_shader_node(self.anno_shader, "ShaderNodeMath",
                                        position = (3.25, 2),
                                        operation = "MAXIMUM",
                                        inputs = {
                                            0 : inverted_add_squares.outputs["Value"],
                                        },
                                        default_inputs = {
                                            1 : 0.0
                                        },
                                    )
        normal_z = self.add_shader_node(self.anno_shader, "ShaderNodeMath",
                                        position = (3.5, 2),
                                        operation = "SQRT",
                                        inputs = {
                                            0 : clamped_squares.outputs["Value"],
                                        },
                                    )
        # Encode Z as 0..1 for Blender's Normal Map node (2 * b - 1).
        encoded_z = self.add_shader_node(self.anno_shader, "ShaderNodeMath",
                                        position = (3.75, 2),
                                        operation = "MULTIPLY_ADD",
                                        name = "NormalEncodeZ",
                                        inputs = {
                                            0 : normal_z.outputs["Value"],
                                        },
                                        default_inputs = {
                                            1 : 0.5,
                                            2 : 0.5,
                                        },
                                    )
        # The games' green counts down the picture, Blender's up.
        green_up = self.add_shader_node(self.anno_shader, "ShaderNodeMath",
                                        position = (3.75, 3),
                                        operation = "MULTIPLY_ADD",
                                        name = "NormalGreenUp",
                                        inputs = {
                                            0 : separate_normal.outputs["Green"],
                                        },
                                        default_inputs = {
                                            1 : -1.0,
                                            2 : 1.0,
                                        },
                                    )
        combine_normal = self.add_shader_node(self.anno_shader, "ShaderNodeCombineColor",
                                        position = (4, 2),
                                        inputs = {
                                            "Red" : separate_normal.outputs["Red"],
                                            "Green" : green_up.outputs["Value"],
                                            "Blue" : encoded_z.outputs["Value"],
                                        },
                                    )
        normal_map = self.add_shader_node(self.anno_shader, "ShaderNodeNormalMap",
                                        position = (5, 2),
                                        default_inputs = {
                                            0 : 1.0,
                                        },
                                        inputs = {
                                            "Color" : combine_normal.outputs["Color"],
                                        },
                                    )
        bump_map = None
        if add_height:
            height_bw = self.add_shader_node(self.anno_shader, "ShaderNodeRGBToBW",
                                            position = (5, 3),
                                            inputs = {
                                                "Color" : self.inputs["cHeight"],
                                            },
                                        )
            bump_map = self.add_shader_node(self.anno_shader, "ShaderNodeBump",
                                            position = (6, 2),
                                            default_inputs = {
                                                0 : height_strength,
                                            },
                                            inputs = {
                                                "Height" : height_bw.outputs["Val"],
                                                "Normal" : normal_map.outputs["Normal"],
                                            },
                                        )
        else: 
            bump_map = self.add_shader_node(self.anno_shader, "ShaderNodeBump",
                                            position = (6, 2),
                                            default_inputs = {
                                                0 : 0.5,
                                            },
                                            inputs = {
                                                "Normal" : normal_map.outputs["Normal"],
                                            },
                                        )
        self.anno_shader.links.new(self.bdsf.inputs["Normal"], bump_map.outputs["Normal"])
        return bump_map

    def add_gloss(self, gloss_key):
        # model_common.fxh:532: psBase.Gloss = saturate(psBase.Gloss *
        # cGlossinessFactor) (shaders that define DISABLE_GLOSS_FACTOR do not
        # read the factor; their template has no "Gloss Factor" input).
        gloss = self.inputs[gloss_key]
        factor = self.inputs.get("Gloss Factor")
        if factor is not None:
            gloss = self.add_shader_node(self.anno_shader, "ShaderNodeMath",
                            position = (2, 0),
                            operation = "MULTIPLY",
                            name = "GlossFactor",
                            inputs = {
                                0 : self.inputs[gloss_key],
                                1 : factor,
                            },
                        ).outputs["Value"]
        roughness = self.add_shader_node(self.anno_shader, "ShaderNodeMath",
                        position = (3, 0),
                        operation = "SUBTRACT",
                        inputs = {
                            1 : gloss,
                        },
                        default_inputs = {
                            0 : 1.0
                        },
                    )
        
        self.anno_shader.links.new(self.bdsf.inputs["Roughness"], roughness.outputs["Value"])

    def add_stone(self, share_key, input_keys):
        """Replaces what the shader got so far by other inputs, by the share in
        *share_key*; *input_keys*: ``{shader input: group input}``."""
        for row, (name, key) in enumerate(input_keys.items()):
            target, new = self.bdsf.inputs[name], self.inputs[key]
            if name == "Roughness":
                new = self.add_shader_node(self.anno_shader, "ShaderNodeMath",
                                position = (3, -1), operation = "SUBTRACT",
                                default_inputs = {0 : 1.0}, inputs = {1 : new},
                            ).outputs["Value"]
            kind = {"RGBA" : "RGBA", "VECTOR" : "VECTOR", "VALUE" : "FLOAT"}[target.type]
            mix = self.add_shader_node(self.anno_shader, "ShaderNodeMix",
                            position = (3.5, -1 - row), data_type = kind)
            sides = [socket for socket in mix.inputs
                     if socket.name in ("A", "B") and socket.type == target.type]
            links = self.anno_shader.links
            links.new(mix.inputs[0], self.inputs[share_key])
            links.new(sides[0], target.links[0].from_socket)
            links.new(sides[1], new)
            links.new(target, next(socket for socket in mix.outputs
                                   if socket.type == target.type))

    def add_metallic(self, metallic_key):
        # functions_pbr.fxh InitPbr reads metallicSample.r (not a luma mix).
        metallic = self.add_shader_node(self.anno_shader, "ShaderNodeSeparateColor",
                                position = (1, 3),
                                inputs = {
                                    "Color" : self.inputs[metallic_key],
                                },
                            )
        
        self.anno_shader.links.new(self.bdsf.inputs["Metallic"], metallic.outputs["Red"])
        return metallic.outputs["Red"]

    def _math(self, operation, position, *values, name = ""):
        """A Math node; each value is a number or the socket that feeds it."""
        node = self.add_shader_node(self.anno_shader, "ShaderNodeMath",
                                    position = position, operation = operation,
                                    **({"name" : name} if name else {}))
        for index, value in enumerate(values):
            if isinstance(value, (int, float)):
                node.inputs[index].default_value = value
            else:
                self.anno_shader.links.new(node.inputs[index], value)
        return node.outputs["Value"]

    def _linear(self, color, position):
        """A CFG colour as the shader gets it: the engine makes it linear first."""
        gamma = color_gamma()
        if gamma is None:
            return color
        return self.add_shader_node(self.anno_shader, "ShaderNodeGamma", position = position,
                                    default_inputs = { "Gamma" : gamma },
                                    inputs = { "Color" : color }).outputs["Color"]

    def _base_color(self):
        return self.bdsf.inputs["Base Color"].links[0].from_socket

    # The nodes named in app/blender_project.PREVIEW_ONLY_INPUTS end the three
    # parts below. The GLB export unhooks their named input, whose default then
    # leaves the picture as it was: glTF cannot hold these rules.

    def add_alpha_test(self, alpha_key, limit_key):
        """Drop what lies below the limit, draw the rest solid; limit 0 = soft alpha.

        AlphaTest(diffuse.a, limit) clips "alpha < limit" (model_common.fxh).
        """
        alpha, limit = self.inputs[alpha_key], self.inputs[limit_key]
        below = self._math("LESS_THAN", (1, 6), alpha, limit)
        kept = self._math("SUBTRACT", (1.5, 6), 1.0, below)
        change = self._math("SUBTRACT", (2, 6), kept, alpha)
        cuts = self._math("GREATER_THAN", (2, 6.5), limit, 0.0)
        result = self._math("MULTIPLY_ADD", (2.5, 6), change, cuts, alpha, name = "AnnoAlphaTest")
        self.anno_shader.links.new(self.bdsf.inputs["Alpha"], result)

    def add_sheen(self, normal, enabled_key, intensity_key, falloff_key, color_key):
        """AddSheenToAlbedo (117 model_common.fxh): towards grazing angles the
        albedo turns into the sheen colour, by (1 - n.v)^falloff * intensity."""
        geometry = self.add_shader_node(self.anno_shader, "ShaderNodeNewGeometry", position = (6, 5))
        facing = self.add_shader_node(self.anno_shader, "ShaderNodeVectorMath",
                                      position = (6.5, 5), operation = "DOT_PRODUCT",
                                      inputs = {
                                          0 : normal.outputs["Normal"],
                                          1 : geometry.outputs["Incoming"],
                                      })
        facing = self._math("MAXIMUM", (7, 5), facing.outputs["Value"], 0.0)
        grazing = self._math("MAXIMUM", (7.5, 5), self._math("SUBTRACT", (7.25, 5), 1.0, facing), 0.0)
        fresnel = self._math("POWER", (8, 5), grazing, self.inputs[falloff_key])
        amount = self._math("MULTIPLY", (8.5, 5), fresnel, self.inputs[intensity_key])
        amount = self._math("MULTIPLY", (9, 5), amount, self.inputs[enabled_key])
        sheen = self.add_shader_node(self.anno_shader, "ShaderNodeMixRGB",
                                     position = (9.5, 5), blend_type = "MIX", name = "AnnoSheen",
                                     default_inputs = { "Fac" : 0.0 },
                                     inputs = {
                                         "Fac" : amount,
                                         "Color1" : self._base_color(),
                                         "Color2" : self._linear(self.inputs[color_key], (9, 4.5)),
                                     })
        self.anno_shader.links.new(self.bdsf.inputs["Base Color"], sheen.outputs["Color"])

    def add_occlusion(self, occlusion_key, metallic):
        """The game multiplies its diffuse light, direct and ambient, by the
        occlusion map (GetAnalyticalDiffuse, GetAmbientLighting). Diffuse is
        the base colour's non-metal part, so metal keeps its reflection colour.
        """
        occlusion = self.inputs[occlusion_key]
        missing = self._math("SUBTRACT", (7, 4), 1.0, occlusion)
        amount = self._math("MULTIPLY_ADD", (7.5, 4), missing, metallic, occlusion)
        darkened = self.add_shader_node(self.anno_shader, "ShaderNodeMixRGB",
                                        position = (10, 5), blend_type = "MULTIPLY",
                                        name = "AnnoOcclusion",
                                        default_inputs = {
                                            "Fac" : 1.0,
                                            "Color2" : (1.0, 1.0, 1.0, 1.0),
                                        },
                                        inputs = {
                                            "Color1" : self._base_color(),
                                            "Color2" : amount,
                                        })
        self.anno_shader.links.new(self.bdsf.inputs["Base Color"], darkened.outputs["Color"])

    def add_emission(self, diffuse, emission_key, night_glow_key):
        
        # The light of windows by night: dark here. How strong it is stands in the program of the game, which an
        # add-on cannot read (10 was invented); "Open in Blender" adds it with the game's own strength (blender_night.py).
        scaled_emissive_color = self.add_shader_node(self.anno_shader, "ShaderNodeVectorMath",         
                            operation = "SCALE",
                            name = "EmissionScale",
                            position = (1, -1),
                            default_inputs = {
                                "Scale": 0.0,
                            },
                            inputs = {
                                "Vector" : self.inputs[emission_key],
                            }
        )
        combined_emissive_color = self.add_shader_node(self.anno_shader, "ShaderNodeVectorMath",         
                            operation = "MULTIPLY",
                            position = (2, -1),
                            inputs = {
                                0 : diffuse.outputs["Color"],
                                1 : scaled_emissive_color.outputs["Vector"],
                            }
        )
        object_info = self.add_shader_node(self.anno_shader, "ShaderNodeObjectInfo",         
                            position = (1, -2),
        )
        random_0_1 = self.add_shader_node(self.anno_shader, "ShaderNodeMath",  
                            operation = "FRACT",   
                            position = (2, -2),
                            inputs = {
                                "Value" : object_info.outputs["Location"],
                            }
        )
        color_ramp_node = self.add_shader_node(self.anno_shader, "ShaderNodeValToRGB",  
                            position = (3, -2),
                            inputs = {
                                "Fac" : random_0_1.outputs["Value"],
                            }
        )

        color_ramp = color_ramp_node.color_ramp
        color_ramp.elements[0].color = (1.0, 0.0, 0.0,1)
        color_ramp.elements[1].position = (2.0/3.0)
        color_ramp.elements[1].color = (0.0, 0.0, 1.0,1)
        
        color_ramp.elements.new(1.0/3.0)
        color_ramp.elements[1].color = (0.0, 1.0, 0.0,1)
        color_ramp.interpolation = "CONSTANT"
        
        location_masked_emission = self.add_shader_node(self.anno_shader, "ShaderNodeVectorMath",         
                            operation = "MULTIPLY",
                            position = (4, -2),
                            inputs = {
                                0 : color_ramp_node.outputs["Color"],
                                1 : self.inputs[night_glow_key],
                            }
        )
        
        final_emission_color = self.add_shader_node(self.anno_shader, "ShaderNodeMixRGB",         
                            blend_type = "MIX",
                            position = (5, -1),
                            default_inputs = {
                                "Color1" : (0.0, 0.0 ,0.0, 1.0)
                            },
                            inputs = {
                                "Fac" : location_masked_emission.outputs["Vector"],
                                "Color2" : combined_emissive_color.outputs["Vector"],
                            }
        )

        self.anno_shader.links.new(self.bdsf.inputs["Emission Color"], final_emission_color.outputs["Color"])
    
        
    def add_shader_node(self, node_tree, node_type, **kwargs):
        node = node_tree.nodes.new(node_type)
        positioning_unit = (300, 300)
        positioning_offset = (0, 3 * positioning_unit[1])
        x,y = kwargs.pop("position", (0,0))
        node.location.x = x* positioning_unit[0] - positioning_offset[0]
        node.location.y = y* positioning_unit[1] - positioning_offset[1]

        if "name" in kwargs and not "label" in kwargs:
            kwargs["label"] = kwargs["name"]

        default_inputs = kwargs.pop("default_inputs", {})
        inputs = kwargs.pop("inputs", {})

        for attr, value in kwargs.items():
            setattr(node, attr, value)

        for input_key, default_value in default_inputs.items():
            nodeinput = None
            if type(input_key) is int: 
                nodeinput = node.inputs[input_key]
            elif type(input_key) is str:
                nodeinput = node.inputs.get(input_key)

            if(nodeinput is None):
                print("We aren't allowed to use this as a defaultInput: " + node_type + " | " + str(input_key))
                continue
            nodeinput.default_value = default_value

        for input_key, input_connector in inputs.items():
            node_tree.links.new(node.inputs[input_key], input_connector)

        return node