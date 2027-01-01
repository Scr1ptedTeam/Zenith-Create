//! Aeronautics 1.3.3 (Simulated Project). Positions are plot-local.
//! Sable's lift units use kg of supported mass, converted once at the Rapier boundary.
use super::*;
use crate::api::{
    airflow,
    materials::{Floating, Material},
    sails,
};
use mod_api::{BlockPart, Direction, LevelHost, Registrar, StateForPlacementEvent};

pub(crate) const PROP: &str = "aeronautics:propeller_bearing";
pub(crate) const GYRO: &str = "aeronautics:gyroscopic_propeller_bearing";
pub(crate) const BURNER: &str = "aeronautics:adjustable_burner";
pub(crate) const VENT: &str = "aeronautics:steam_vent";

struct Sail;
#[mod_api::horizon_part]
impl BlockPart for Sail {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        e: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        crate::mech::placement(level, e)
    }
}

pub(crate) fn register(r: &mut dyn Registrar) {
    for c in bearing::COLORS {
        let name = format!("simulated:{c}_symmetric_sail");
        let key = r.block_key(&name);
        r.block_part(key, Sail);
        sails::register(&name, |s| {
            Some(sails::Sail {
                normal: match s.get("axis")? {
                    "x" => Direction::East,
                    "y" => Direction::Up,
                    _ => Direction::South,
                },
                lift: 0.0,
                drag: 1.75,
            })
        });
        api::materials::set(
            &format!("aeronautics:{c}_envelope"),
            Material::weight(0.25).air_drag(0.33),
        );
    }
    for id in ["aeronautics:levitite", "aeronautics:pearlescent_levitite"] {
        api::materials::set(
            id,
            Material::weight(1.0).floating(Floating {
                prevent_self_lift: true,
                scale_with_pressure: false,
                scale_friction_with_gravity: true,
                lift_strength: 10.0,
                transition_speed: 3.0,
                slow_vertical_friction: 2.0,
                fast_vertical_friction: 0.1,
                slow_horizontal_friction: 1.5,
                fast_horizontal_friction: 0.05,
            }),
        );
    }
}

pub(crate) fn rotors(
    host: &mut dyn ServerHost,
    world: &mut LevelWorld,
    dim: &str,
    level: LevelRef,
    nodes: &HashMap<IVec3, kinetics::Node>,
    speeds: &HashMap<IVec3, f64>,
    on_body: &HashMap<IVec3, (u64, IVec3)>,
) {
    let mut winds = Vec::new();
    for sub in world.subs.values() {
        let Some((at, start)) = sub.bearing else {
            continue;
        };
        let Some(node) = nodes.get(&at) else { continue };
        if !matches!(node.kind, kinetics::Kind::Bearing { windmill: false }) {
            continue;
        }
        let rpm = speeds.get(&at).copied().unwrap_or_default();
        if rpm.abs() < 0.01 {
            continue;
        }
        let Some(state) = level.block_state(&*host, at.to_array()) else {
            continue;
        };
        if !matches!(block_id(&*host, state).as_str(), PROP | GYRO) {
            continue;
        }
        let axis = kinetics::unit(node.axis) * node.dir;
        let mut count = 0.0_f64;
        let mut outer = 0.0_f64;
        for v in &sub.visuals {
            if !bearing::sail_material(
                &*host,
                level,
                v.state,
                sub.plot.unwrap_or_default() + v.local,
            ) {
                continue;
            }
            count += 1.0;
            outer = outer.max((v.local - start).cross(axis).as_dvec3().length() + 0.5);
        }
        if count == 0.0 {
            continue;
        }
        let speed = rpm * node.dir as f64;
        let direction = axis.as_dvec3();
        if let Some(&(id, local)) = on_body.get(&at)
            && let Some(pose) = world.scene.pose(id)
        {
            let center = pose.to_world(local.as_dvec3() + 0.5);
            let force = count.powf(1.5) * speed * 0.2 * air_pressure(center.y, world.top_y);
            world.scene.apply_impulse(
                id,
                pose.rotation * direction * (force * physics::SABLE_MASS * DT),
                center,
            );
        }
        winds.push((at, direction, outer, count, speed));
    }
    for (at, direction, outer, count, speed) in winds {
        let layer = [airflow::Layer {
            offset: 1.0,
            inner: 0.0,
            outer,
        }];
        let wind = airflow::Flow {
            pos: at.to_array(),
            direction: direction.to_array(),
            airflow: count.sqrt() * speed * 0.05,
            layers: &layer,
        };
        airflow::push(host, &api::bodies::Bodies::new(world, dim, level), &wind);
    }
}

#[derive(Default)]
pub(crate) struct Balloons(HashMap<u64, Layout>);
struct Layout {
    revision: u64,
    chambers: Vec<Chamber>,
}
struct Chamber {
    heaters: Vec<IVec3>,
    capacity: f64,
    center: DVec3,
    amount: f64,
}
const SIDES: [IVec3; 4] = [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z];

// Air escapes sideways or upwards but never through the open bottom. A hole in a
// low layer only vents that layer and the air below it. Never double count two burners.
fn chambers(
    walls: &std::collections::HashSet<IVec3>,
    solids: &std::collections::HashSet<IVec3>,
    heaters: &[IVec3],
) -> Vec<Chamber> {
    use std::collections::HashSet;
    if heaters.is_empty() || walls.is_empty() {
        return vec![];
    }
    let low = walls.iter().copied().reduce(IVec3::min).unwrap();
    let high = walls.iter().copied().reduce(IVec3::max).unwrap();
    let mut out: Vec<Chamber> = Vec::new();
    let mut owners = HashMap::<IVec3, usize>::new();
    let mut budget = 65536usize;
    for &heater in heaters {
        let mut seed = heater + IVec3::Y;
        while seed.y < high.y && !walls.contains(&seed) {
            seed += IVec3::Y;
        }
        if !walls.contains(&seed) {
            continue;
        }
        seed -= IVec3::Y;
        if let Some(i) = owners.get(&seed) {
            out[*i].heaters.push(heater);
            continue;
        }
        let mut cells = HashSet::new();
        let mut frontier = vec![seed];
        while !frontier.is_empty() && budget > 0 {
            let mut layer = HashSet::new();
            let mut valid = true;
            while let Some(p) = frontier.pop() {
                if walls.contains(&p) || !layer.insert(p) {
                    continue;
                }
                if budget == 0
                    || p.x <= low.x
                    || p.x >= high.x
                    || p.z <= low.z
                    || p.z >= high.z
                    || p.y <= heater.y
                    || owners.contains_key(&p)
                    || !(walls.contains(&(p + IVec3::Y)) || cells.contains(&(p + IVec3::Y)))
                {
                    valid = false;
                    break;
                }
                budget -= 1;
                frontier.extend(SIDES.map(|d| p + d));
            }
            if !valid || layer.is_empty() {
                break;
            }
            frontier.extend(layer.iter().map(|p| *p - IVec3::Y));
            cells.extend(layer);
        }
        if cells.is_empty() {
            continue;
        }
        let mut center = DVec3::ZERO;
        let mut capacity = 0.0_f64;
        for &p in &cells {
            owners.insert(p, out.len());
            if !solids.contains(&p) {
                center += p.as_dvec3() + 0.5;
                capacity += 1.;
            }
        }
        out.push(Chamber {
            heaters: vec![heater],
            capacity,
            center: center / capacity.max(1.0),
            amount: 0.,
        });
    }
    out
}

fn layout(host: &dyn Host, sub: &SubLevel) -> Layout {
    let mut walls = std::collections::HashSet::new();
    let mut heaters = Vec::new();
    let mut solids = std::collections::HashSet::new();
    for v in &sub.visuals {
        let id = block_id(host, v.state);
        if matches!(id.as_str(), BURNER | VENT) {
            heaters.push(v.local);
        }
        if (id.starts_with("aeronautics:")
            && (id.ends_with("_envelope") || id.ends_with("_envelope_encased_shaft")))
            || (id.starts_with("minecraft:") && id.ends_with("_wool"))
        {
            walls.insert(v.local);
        }
        solids.insert(v.local);
    }
    heaters.sort_by_key(|p| (p.y, p.x, p.z));
    Layout {
        revision: sub.rev,
        chambers: chambers(&walls, &solids, &heaters),
    }
}

// SteamVentBlockEntity searches down for a working boiler, up to 80 blocks.
fn output(host: &dyn Host, level: LevelRef, dim: &str, pos: IVec3) -> f64 {
    let power = level
        .best_neighbor_signal(host, pos.to_array())
        .unwrap_or_default() as f64
        / 15.;
    if power <= 0. {
        return 0.;
    }
    let Some(state) = level.block_state(host, pos.to_array()) else {
        return 0.;
    };
    match block_id(host, state).as_str() {
        BURNER => 500. * power,
        VENT => {
            for depth in 1..=80 {
                let at = pos - IVec3::Y * depth;
                let Some(s) = level.block_state(host, at.to_array()) else {
                    break;
                };
                if fluids::boils(&block_id(host, s)) {
                    return 5000.
                        * power
                        * steam::efficiency(host, dim, level, at).clamp(0., 1.) as f64;
                }
            }
            0.
        }
        _ => 0.,
    }
}

pub(crate) fn emitter_tick(
    host: &mut dyn ServerHost,
    level: LevelRef,
    dim: &str,
    pos: IVec3,
    state: &str,
) {
    let active = level.has_neighbor_signal(&*host, pos.to_array());
    if (kinetics::prop(state, "powered") == Some("true")) != active {
        let updated = plotsrv::with_prop(state, "powered", if active { "true" } else { "false" });
        create::set_state_pub(host, dim, pos.to_array(), &updated);
    }
    if active && !plot::in_area(pos.x, pos.z) && fx::rand() < 0.40 {
        let steam = kinetics::block_of(state) == VENT;
        if !steam || output(host, level, dim, pos) > 0.0 {
            burner::hot_air(
                host,
                level,
                pos,
                steam,
                kinetics::prop(state, "variant") == Some("soulful"),
            );
        }
    }
}

pub(crate) fn lift(host: &dyn Host, world: &mut LevelWorld, level: LevelRef, dim: &str) {
    let profiles = &mut world.balloons.0;
    profiles.retain(|id, _| world.subs.contains_key(id));
    for (&id, sub) in &world.subs {
        let Some(base) = sub.plot else { continue };
        let Some(pose) = world.scene.pose(id) else {
            continue;
        };
        let entry = profiles.entry(id).or_insert_with(|| layout(host, sub));
        if entry.revision != sub.rev {
            let mut fresh = layout(host, sub);
            for cell in &mut fresh.chambers {
                if let Some(old) = entry
                    .chambers
                    .iter()
                    .find(|v| v.heaters.contains(&cell.heaters[0]))
                {
                    cell.amount = old.amount.min(cell.capacity);
                }
            }
            *entry = fresh;
        }
        for c in &mut entry.chambers {
            if c.capacity < 1. {
                continue;
            }
            let target = c
                .heaters
                .iter()
                .map(|p| output(host, level, dim, base + *p))
                .sum::<f64>()
                .min(c.capacity);
            let diff = target - c.amount;
            let x = diff / (c.capacity * 0.05);
            c.amount += diff / 180.0 * (1.0 + 5.0 / (1.0 + 3.0 * x * x));
            if c.amount < 0.001 {
                continue;
            }
            let center = pose.to_world(c.center);
            let force = world.scene.gravity()
                * c.amount
                * 1.5
                * air_pressure(center.y, world.top_y)
                * physics::SABLE_MASS;
            world
                .scene
                .apply_impulse(id, DVec3::Y * (force * DT), center);
        }
    }
}
