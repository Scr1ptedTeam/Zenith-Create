# Create Aeronautics · 0.1.12

![Horizon 26.4.1](docs/screens/aeronautics.png)

**RU** · В одной вкладке 58 запрошенных позиций, медная ручка, творческий посох и шарик слизи. Цветные варианты сгруппированы. Команда выдачи успешно отработала для всех 61 записей. Таблица сохраняет порядок исходного списка. Отметка «Код» указывает на реализацию, поведение в игре отдельно не проверялось. У ингредиентов указаны рецепты. [Известные отличия](AERONAUTICS_DIFFERENCES.md).

**EN** · One tab covers all 58 requested entries plus a copper handle, creative staff and slimeball. All 61 passed an in-game give command. Rows follow the original checklist. “Code” links to an implementation without a separate gameplay check. Ingredients link to recipes. [Known differences](AERONAUTICS_DIFFERENCES.md) include cross-mod integration, FE transfer at docking connectors, configuration and Ponder scenes.

## Horizon 26.4.1 · Windows x64

- [Iron Handle](docs/screens/handle.png) · Shift + ПКМ, за ручку поднята платформа из четырёх досок. / Held Shift + right-click and lifted a four-plank platform by its handle.
- [Throttle Lever](docs/screens/throttle.png) · Сигнал 15 зажёг только лампу-опору. Проверены пол, потолок и стена. / Level 15 powered only the support lamp. Tested floor, ceiling and wall mounts.
- [Steering Wheel](docs/screens/wheel.png) · После поворота мышью целевой и фактический углы достигли 60°. / Target and actual angle both reached 60°.
- [Linked Typewriter](docs/screens/typewriter.png) · Shift + ПКМ открыл редактор клавиш, Esc закрыл его. / Shift + right-click opened the keyboard editor. Esc closed it.
- [Portable Engine](docs/screens/engine.png) · У голубого варианта после заправки осталось 4 из 5 углей, BurnTime 1579. / The cyan variant consumed one of five coal, with 1579 burn ticks remaining.

## Simulated · Aeronautics · Offroad

| # | Item | ID | Проверка / Check | Код / Source |
|---:|---|---|---|---|
| 1 | Physics Assembler | `simulated:physics_assembler` | Код / Code | [assembler.rs](src/assembler.rs) |
| 2 | Honey Glue | `simulated:honey_glue` | Код / Code | [honey.rs](src/honey.rs) |
| 3 | Contraption Diagram | `simulated:contraption_diagram` | Код / Code | [diagram.rs](src/flight/diagram.rs) |
| 4 | Iron Handle | `simulated:iron_handle` | Подъём / Lift | [handle.rs](src/flight/handle.rs) |
| 5 | Swivel Bearing | `simulated:swivel_bearing` | Сборка / Assembly | [swivel_bearing.rs](src/flight/swivel_bearing.rs) |
| 6 | Torsion Spring | `simulated:torsion_spring` | Код / Code | [torsion_spring.rs](src/flight/torsion_spring.rs) |
| 7 | Spring | `simulated:spring` | Код / Code | [spring.rs](src/flight/spring.rs) |
| 8 | Wooden Propeller | `aeronautics:wooden_propeller` | Код / Code | [propellers.rs](src/propellers.rs) |
| 9 | Andesite Propeller | `aeronautics:andesite_propeller` | Код / Code | [propellers.rs](src/propellers.rs) |
| 10 | Smart Propeller | `aeronautics:smart_propeller` | Код / Code | [smart_propeller.rs](src/flight/smart_propeller.rs) |
| 11 | Propeller Bearing | `aeronautics:propeller_bearing` | Код / Code | [propeller_bearing.rs](src/flight/propeller_bearing.rs) |
| 12 | Gyroscopic Propeller Bearing | `aeronautics:gyroscopic_propeller_bearing` | Код / Code | [propeller_bearing.rs](src/flight/propeller_bearing.rs) |
| 13 | Hot Air Burner | `aeronautics:adjustable_burner` | Код / Code | [hot_air.rs](src/flight/hot_air.rs) |
| 14 | Hot Air Envelope | `aeronautics:white_envelope` | Код / Code | [envelope.rs](src/flight/envelope.rs) |
| 15 | Steam Vent | `aeronautics:steam_vent` | Код / Code | [hot_air.rs](src/flight/hot_air.rs) |
| 16 | Levitite | `aeronautics:levitite` | Код / Code | [levitite.rs](src/flight/levitite.rs) |
| 17 | Pearlescent Levitite | `aeronautics:pearlescent_levitite` | Код / Code | [levitite.rs](src/flight/levitite.rs) |
| 18 | Levitite Blend Bucket | `aeronautics:levitite_blend_bucket` | Код / Code | [blend.rs](src/flight/blend.rs) |
| 19 | Symmetric Sail | `simulated:white_symmetric_sail` | Код / Code | [sails.rs](src/flight/sails.rs) |
| 20 | Steering Wheel | `simulated:steering_wheel` | Поворот / Turn | [steering_wheel.rs](src/flight/steering_wheel.rs) |
| 21 | Throttle Lever | `simulated:throttle_lever` | Сигнал / Signal | [throttle_lever.rs](src/flight/throttle_lever.rs) |
| 22 | Analog Transmission | `simulated:analog_transmission` | Код / Code | [transmission.rs](src/flight/transmission.rs) |
| 23 | Directional Gearshift | `simulated:directional_gearshift` | Код / Code | [gearshift.rs](src/flight/gearshift.rs) |
| 24 | Gyroscopic Mechanism | `simulated:gyroscopic_mechanism` | Рецепт / Recipe | [gyroscopic_mechanism.json](data/physblock_aeronautics/recipe/sequenced_assembly/gyroscopic_mechanism.json) |
| 25 | Altitude Sensor | `simulated:altitude_sensor` | Код / Code | [altitude_sensor.rs](src/flight/altitude_sensor.rs) |
| 26 | Velocity Sensor | `simulated:velocity_sensor` | Код / Code | [velocity_sensor.rs](src/flight/velocity_sensor.rs) |
| 27 | Gimbal Sensor | `simulated:gimbal_sensor` | Код / Code | [gimbal_sensor.rs](src/flight/gimbal_sensor.rs) |
| 28 | Optical Sensor | `simulated:optical_sensor` | Код / Code | [lasers.rs](src/flight/lasers.rs) |
| 29 | Laser Pointer | `simulated:laser_pointer` | Код / Code | [lasers.rs](src/flight/lasers.rs) |
| 30 | Laser Sensor | `simulated:laser_sensor` | Код / Code | [lasers.rs](src/flight/lasers.rs) |
| 31 | Navigation Table | `simulated:navigation_table` | Код / Code | [nav_table.rs](src/flight/nav_table.rs) |
| 32 | Redstone Accumulator | `simulated:redstone_accumulator` | Код / Code | [counters.rs](src/flight/counters.rs) |
| 33 | Redstone Inductor | `simulated:redstone_inductor` | Код / Code | [counters.rs](src/flight/counters.rs) |
| 34 | Redstone Magnet | `simulated:redstone_magnet` | Код / Code | [magnet.rs](src/flight/magnet.rs) |
| 35 | Directional Linked Receiver | `simulated:directional_linked_receiver` | Код / Code | [link_receivers.rs](src/flight/link_receivers.rs) |
| 36 | Modulating Linked Receiver | `simulated:modulating_linked_receiver` | Код / Code | [link_receivers.rs](src/flight/link_receivers.rs) |
| 37 | Engine Assembly | `simulated:engine_assembly` | Рецепт / Recipe | [engine_assembly.json](data/physblock_aeronautics/recipe/sequenced_assembly/engine_assembly.json) |
| 38 | Red Portable Engine | `simulated:red_portable_engine` | Голубой вариант / Cyan | [portable_engine.rs](src/flight/portable_engine.rs) |
| 39 | Borehead Bearing | `offroad:borehead_bearing` | Код / Code | [borehead_bearing.rs](src/flight/borehead_bearing.rs) |
| 40 | Rock Cutting Wheel | `offroad:rockcutting_wheel` | Код / Code | [rockcutting_wheel.rs](src/flight/rockcutting_wheel.rs) |
| 41 | Auger Shaft | `simulated:auger_shaft` | Код / Code | [auger.rs](src/flight/auger.rs) |
| 42 | Auger Cogwheel | `simulated:auger_cog` | Код / Code | [auger.rs](src/flight/auger.rs) |
| 43 | Rope Winch | `simulated:rope_winch` | Код / Code | [rope.rs](src/rope.rs) |
| 44 | Rope Connector | `simulated:rope_connector` | Код / Code | [rope.rs](src/rope.rs) |
| 45 | Rope Coupling | `simulated:rope_coupling` | Код / Code | [rope.rs](src/rope.rs) |
| 46 | Docking Connector | `simulated:docking_connector` | Код / Code | [docking_connector.rs](src/flight/docking_connector.rs) |
| 47 | Wheel Mount | `offroad:wheel_mount` | Код / Code | [wheel.rs](src/wheel.rs) |
| 48 | Small Tire | `offroad:small_tire` | Код / Code | [wheel.rs](src/wheel.rs) |
| 49 | Large Tire | `offroad:large_tire` | Код / Code | [wheel.rs](src/wheel.rs) |
| 50 | Monstrous Tire | `offroad:monstrous_tire` | Код / Code | [wheel.rs](src/wheel.rs) |
| 51 | Tire | `offroad:tire` | Код / Code | [wheel.rs](src/wheel.rs) |
| 52 | Aviator’s Goggles | `aeronautics:aviators_goggles` | Код / Code | [sky.rs](src/flight/sky.rs) |
| 53 | Linked Typewriter | `simulated:linked_typewriter` | Окно / Editor | [linked_typewriter.rs](src/flight/linked_typewriter.rs) |
| 54 | White Nameplate | `simulated:white_nameplate` | Код / Code | [nameplate.rs](src/flight/nameplate.rs) |
| 55 | Mounted Potato Cannon | `aeronautics:mounted_potato_cannon` | Код / Code | [cannon.rs](src/flight/cannon.rs) |
| 56 | Plunger Launcher | `simulated:plunger_launcher` | Код / Code | [plunger.rs](src/flight/plunger.rs) |
| 57 | End Stone Powder | `aeronautics:end_stone_powder` | Рецепт / Recipe | [end_stone_powder.json](data/physblock_aeronautics/recipe/crushing/end_stone_powder.json) |
| 58 | Music Disc · Cloud Skipper | `aeronautics:music_disc_cloud_skipper` | Код / Code | [sky.rs](src/flight/sky.rs) |

## Проверка / Verification

Run `python tools/verify_flight.py`. Optional arguments `--sources PATH` and `--extracted PATH` compare the Simulated Project source tree and the three unpacked NeoForge modules. Checked with 1.3.3 against 95 Simulated, 43 Aeronautics and 3 Offroad blockstate names. The fluid is registered by the fluid API. The launcher fetches the published 1.3.2 resource jars pinned in `horizon-mod.toml`. A name match does not establish full model or simulation parity.
