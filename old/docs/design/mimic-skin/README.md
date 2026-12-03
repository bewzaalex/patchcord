# MIMIC rack skin

Proposal for review. The selected reference gives this MIMIC a blue-gray shell, a continuous
thin light outline across the ivory insert and navy header, a red stripe on the shell, recessed
rectangular vents and black ribbed knobs. The amber displays and port ring colors follow the
current MIMIC. The stripe is decorative.

## Geometry and implementation

The SVGs are redrawn vector specimens in the source screenshots' coordinate spaces. The artwork
positions below are measured in those coordinate spaces. Rust layout and hit targets continue to
come from face geometry. The two SVGs are approval references for appearance, with the table below
recording the nominal anchors used to compare them to the original screenshots.

| Anchor | Wide x, y | Wrapped x, y |
| --- | --- | --- |
| SPLIT center | 456.5, 32 | 479.5, 32 |
| IN jack center | 468, 91 | 491, 91 |
| GROUP lever, LINE | 592, 90 | 615, 90 |
| PRESET lever, RADIO | 725, 96 | 748, 96 |
| PRESET window outside top left | 748, 57 | 771, 57 |
| AMOUNT center | 978, 90 | 168, 278 |
| CHARACTER center, NOISE for RADIO | 1131, 90 | 321, 278 |
| MIX center | 1284, 90 | 474, 278 |
| BYPASS center | 1413, 32 | 604, 220 |
| OUT jack center | 1413, 91 | 604, 279 |

- Keep one frame for the PipeWire node. In the wrapped layout, IN and the selector piece stay on
  the first unit, and the knob piece and OUT go on the next. Clip the light insert to the same
  matching torn outlines as the navy band. VOICE and SPLIT appear on the first fragment, BYPASS
  stays over OUT on the second. The screen and device keys appear once.
- The stationary fill, header stripe and print are face artwork. Draw the insert before the band
  and use the current frame-part geometry for both, including each wrap edge. Keep the selector,
  knob, meter, SPLIT and BYPASS state layers attached to their current anchors.
- Use the current `MimGeo`, section geometry and hit-testing. The selectors occupy `MIM_W = 202`,
  the knob piece `MIM_KNOBS_W = 270`, the knob step is 90 and the knob radius stays `KNOB_BIG = 14`
  in scene units. The working view in the example is LINE · RADIO. CHARACTER remains dynamic for
  all presets and its labels must fit using the production font-width checks.
- The shell shades from `#405768` to `#243B50`. Use navy `#233E54` for the frame band,
  `#B8C7D0` for its outline, ivory `#C7C1B6` for the insert midpoint, `#24282B` for print on
  ivory and `#B7383D` for the chassis stripe. Keep shadows short and hardware matte.
- The sketches are for RACK at two widths. DESK would need its own preview before shipping the
  skin there. Keep MIXER and standard devices on their current rendering path.

Generate the SVGs with `python3 docs/design/mimic-skin/mockup.py`. Export each PNG with
`rsvg-convert INPUT.svg -o OUTPUT.png`.
