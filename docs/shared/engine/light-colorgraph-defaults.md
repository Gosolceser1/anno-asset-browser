# LIGHT ColorGraph key defaults — Anno 1800 and Anno 117

E22. Read in the installed executables with `anno_research <game> code` on
2026-12-26.

Both games initialise a ColorGraph key before they read its fields. A key that
does not name a colour therefore does **not** inherit the previous key or the
lamp's `Diffuse.rgba`: it starts at **white** `(c.r, c.g, c.b, c.a) = (1,1,1,1)`
and the missing field simply stays at that value. The time field `t` starts at 0.

## Anno 1800

`0x141CF7F60` is the ColorGraph array/key reader called by the LIGHT reader
`0x141CA2C40` (`0x141CA2F11`, `0x141CA2F76`). For each key:

- `0x141CF8159  movaps xmm0,xmmword ptr [0x14550F620]` loads the four floats
  `(0, 1, 1, 1)`; `0x141CF8160 movups [rbp-51h],xmm0` puts them in the
  20-byte temporary key (`t` and the RGB colour).
- `0x141CF8164 mov dword ptr [rbp-41h],3F800000h` sets its alpha to 1.0f.
- The five field calls follow at `0x141CF818D..0x141CF81D9`: the same generic
  string-key reader (`0x140090960`) writes **only the fields the key names**
  (`t`, `c.r`, `c.g`, `c.b`, `c.a`; in order at `+0,+4,+8,+0C,+10`). The
  resulting 20 bytes are copied to the array at `0x141CF81EA..0x141CF81F7`.

## Anno 117

`0x14233AD10` is the ColorGraph array/key reader called by the LIGHT reader
`0x1423311C0` (`0x142331554`, `0x1423315D9`). For each key:

- `0x14233AE71  vmovdqu xmm7,[0x146327360]` loads `(0, 1, 1, 1)` and
  `0x14233AE79 vmovss xmm8,[0x146323CB0]` loads `1.0f`.
- `0x14233AECA vmovups [rbp-69h],xmm7` stores the first four floats and
  `0x14233AECF vmovss [rbp-59h],xmm8` stores the alpha. `0x14233AEE4` calls
  `0x144DDB590` (a jump to `0x155589C20`), which reads `t`, `c.r`, `c.g`,
  `c.b`, `c.a` at `+0,+4,+8,+0C,+10` with the optional-reader
  `0x14042E8E0`; only the fields present overwrite the defaults.
- The 20-byte key is copied to the array at `0x14233AF05..0x14233AF14`.

This also settles the uncertainty noted in the Rust reader comment: none of
the shipped files leaves a field out, but if one did, its value would be white
with alpha 1 (and t 0), not unknown or the prior key.
