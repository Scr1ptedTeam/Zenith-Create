# Create Aeronautics · 0.1.10

**RU** · Вкладка содержит 139 предметов из трёх модулей. В таблице перечислены 58 основных позиций в порядке инвентаря. Цветовые варианты учитываются вместе. «Проверено» относится только к опыту, описанному ниже. «Частично» означает, что есть код поведения, но проверены не все режимы. «Ожидает» означает, что специфическая механика ещё не перенесена. Ни одна строка не обещает полного совпадения с Java.

**EN** · The tab contains 139 items from three modules. The table follows the first 58 inventory entries. Colour variants are grouped. Tested means the specific scenario below was observed. Partial means native behaviour exists but needs more work or verification. Pending means the item's own behaviour has yet to be ported. No entry implies full Java parity.

- Horizon 26.4.1 · At Y=72 the altitude sensor powered dust at level 5. The accumulator held its charge without input and drained with side power. The inductor ramped down after input removal. The directional gearshift changed sides, and the analog transmission read levels 0 and 15. Exact shaft RPM and moving-body velocity were not measured.
- A hollow envelope with a powered burner lifted an assembled body. A motor turned a bearing with five sails. This does not establish gyroscopic stabilization.

| # | Item | ID | Статус / Status | Rust |
|---:|---|---|---|---|
| 1 | Physics Assembler | `simulated:physics_assembler` | Частично / Partial | [src](src/assembler.rs) |
| 2 | Honey Glue | `simulated:honey_glue` | Частично / Partial | [src](src/honey.rs) |
| 3 | Contraption Diagram | `simulated:contraption_diagram` | Ожидает / Pending | — |
| 4 | Iron Handle | `simulated:iron_handle` | Ожидает / Pending | — |
| 5 | Swivel Bearing | `simulated:swivel_bearing` | Ожидает / Pending | — |
| 6 | Torsion Spring | `simulated:torsion_spring` | Ожидает / Pending | — |
| 7 | Spring | `simulated:spring` | Ожидает / Pending | — |
| 8 | Wooden Propeller | `aeronautics:wooden_propeller` | Частично / Partial | [src](src/kinetics.rs) |
| 9 | Andesite Propeller | `aeronautics:andesite_propeller` | Частично / Partial | [src](src/kinetics.rs) |
| 10 | Smart Propeller | `aeronautics:smart_propeller` | Ожидает / Pending | — |
| 11 | Propeller Bearing | `aeronautics:propeller_bearing` | Проверено / Tested | [src](src/bearing.rs) |
| 12 | Gyroscopic Propeller Bearing | `aeronautics:gyroscopic_propeller_bearing` | Частично / Partial | [src](src/bearing.rs) |
| 13 | Hot Air Burner | `aeronautics:adjustable_burner` | Проверено / Tested | [src](src/aeronautics.rs) |
| 14 | Hot Air Envelope | `aeronautics:white_envelope` | Проверено / Tested | [src](src/aeronautics.rs) |
| 15 | Steam Vent | `aeronautics:steam_vent` | Частично / Partial | [src](src/aeronautics.rs) |
| 16 | Levitite | `aeronautics:levitite` | Частично / Partial | [src](src/aeronautics.rs) |
| 17 | Pearlescent Levitite | `aeronautics:pearlescent_levitite` | Частично / Partial | [src](src/aeronautics.rs) |
| 18 | Levitite Blend Bucket | `aeronautics:levitite_blend_bucket` | Ожидает / Pending | — |
| 19 | Symmetric Sail | `simulated:white_symmetric_sail` | Проверено / Tested | [src](src/aeronautics.rs) |
| 20 | Steering Wheel | `simulated:steering_wheel` | Ожидает / Pending | — |
| 21 | Throttle Lever | `simulated:throttle_lever` | Ожидает / Pending | — |
| 22 | Analog Transmission | `simulated:analog_transmission` | Частично / Partial | [src](src/simulated.rs) |
| 23 | Directional Gearshift | `simulated:directional_gearshift` | Частично / Partial | [src](src/simulated.rs) |
| 24 | Gyroscopic Mechanism | `simulated:gyroscopic_mechanism` | Ожидает / Pending | — |
| 25 | Altitude Sensor | `simulated:altitude_sensor` | Проверено / Tested | [src](src/simulated.rs) |
| 26 | Velocity Sensor | `simulated:velocity_sensor` | Частично / Partial | [src](src/simulated.rs) |
| 27 | Gimbal Sensor | `simulated:gimbal_sensor` | Ожидает / Pending | — |
| 28 | Optical Sensor | `simulated:optical_sensor` | Ожидает / Pending | — |
| 29 | Laser Pointer | `simulated:laser_pointer` | Ожидает / Pending | — |
| 30 | Laser Sensor | `simulated:laser_sensor` | Ожидает / Pending | — |
| 31 | Navigation Table | `simulated:navigation_table` | Ожидает / Pending | — |
| 32 | Redstone Accumulator | `simulated:redstone_accumulator` | Проверено / Tested | [src](src/simulated.rs) |
| 33 | Redstone Inductor | `simulated:redstone_inductor` | Проверено / Tested | [src](src/simulated.rs) |
| 34 | Redstone Magnet | `simulated:redstone_magnet` | Ожидает / Pending | — |
| 35 | Directional Linked Receiver | `simulated:directional_linked_receiver` | Ожидает / Pending | — |
| 36 | Modulating Linked Receiver | `simulated:modulating_linked_receiver` | Ожидает / Pending | — |
| 37 | Engine Assembly | `simulated:engine_assembly` | Ожидает / Pending | — |
| 38 | Red Portable Engine | `simulated:red_portable_engine` | Ожидает / Pending | — |
| 39 | Borehead Bearing | `offroad:borehead_bearing` | Ожидает / Pending | — |
| 40 | Rock Cutting Wheel | `offroad:rockcutting_wheel` | Ожидает / Pending | — |
| 41 | Auger Shaft | `simulated:auger_shaft` | Ожидает / Pending | — |
| 42 | Auger Cogwheel | `simulated:auger_cog` | Ожидает / Pending | — |
| 43 | Rope Winch | `simulated:rope_winch` | Частично / Partial | [src](src/rope.rs) |
| 44 | Rope Connector | `simulated:rope_connector` | Частично / Partial | [src](src/rope.rs) |
| 45 | Rope Coupling | `simulated:rope_coupling` | Частично / Partial | [src](src/rope.rs) |
| 46 | Docking Connector | `simulated:docking_connector` | Ожидает / Pending | — |
| 47 | Wheel Mount | `offroad:wheel_mount` | Частично / Partial | [src](src/wheel.rs) |
| 48 | Small Tire | `offroad:small_tire` | Частично / Partial | [src](src/wheel.rs) |
| 49 | Large Tire | `offroad:large_tire` | Частично / Partial | [src](src/wheel.rs) |
| 50 | Monstrous Tire | `offroad:monstrous_tire` | Частично / Partial | [src](src/wheel.rs) |
| 51 | Tire | `offroad:tire` | Частично / Partial | [src](src/wheel.rs) |
| 52 | Aviator’s Goggles | `aeronautics:aviators_goggles` | Ожидает / Pending | — |
| 53 | Linked Typewriter | `simulated:linked_typewriter` | Ожидает / Pending | — |
| 54 | White Nameplate | `simulated:white_nameplate` | Ожидает / Pending | — |
| 55 | Mounted Potato Cannon | `aeronautics:mounted_potato_cannon` | Ожидает / Pending | — |
| 56 | Plunger Launcher | `simulated:plunger_launcher` | Ожидает / Pending | — |
| 57 | End Stone Powder | `aeronautics:end_stone_powder` | Ожидает / Pending | — |
| 58 | Music Disc · Cloud Skipper | `aeronautics:music_disc_cloud_skipper` | Ожидает / Pending | — |
