//! Simulated 1.3.3. The analogue level is stored in the block state so
//! neighbour queries never need to borrow the physics scene or the ticking BE.
use super::*;
use crate::api::kinetics::{KineticBlock, Part, Shape, cross_axis};
use crate::kinetics::{axis_sign, block_of, prop};
use crate::transport::{dir_of, facing_vec, state_at};
use mod_api::{
    BlockEntityPart, BlockEntityTickReply, BlockPart, Direction, LevelHost, Registrar, Tag,
};

const SHIFT: &str = "simulated:directional_gearshift";
const TRANS: &str = "simulated:analog_transmission";
const ALT: &str = "simulated:altitude_sensor";
const VEL: &str = "simulated:velocity_sensor";
const ACC: &str = "simulated:redstone_accumulator";
const IND: &str = "simulated:redstone_inductor";

struct Control;
pub(crate) fn register(r: &mut dyn Registrar) {
    for model in PARTIALS {
        api::draw::load_model(model);
    }
    for id in [SHIFT, TRANS, ALT, VEL, ACC, IND] {
        let ty = match id {
            SHIFT => KineticBlock::new(id)
                .shape(|s| {
                    let sign = i32::from(s.is("left_powered")) - i32::from(s.is("right_powered"));
                    Shape::split(cross_axis(s), sign as f32)
                })
                .register(r),
            TRANS => KineticBlock::new(id)
                .outer_cog(|s| {
                    match s
                        .get("strength")
                        .and_then(|s| s.parse::<u8>().ok())
                        .unwrap_or(0)
                    {
                        0 => 1.,
                        v => (15 - v.min(15)) as f32 / 16.,
                    }
                })
                .part(
                    Part::along_axis("simulated:block/analog_transmission/gear")
                        .outer()
                        .cog_phase(),
                )
                .register(r),
            _ => {
                api::wrench::allow(id);
                r.block_entity_type(id).blocks(&[id]).build()
            }
        };
        if let Err(err) = r.block_entity_part(&ty, Control) {
            eprintln!("simulated {id}: {err:?}");
        }
    }
    for id in [IND, ACC] {
        api::values::Interval {
            key: "InputDelay",
            title: "block.simulated.redstone_accumulator.input_delay",
            min: if id == ACC { 2 } else { 0 },
            max: 72000,
            default: 10,
            ticks: 59,
            zero: None,
            click: Some(invert),
            inverts: true,
            center: [0.5, if id == ACC { 6.6 / 16. } else { 5.5 / 16. }, 0.5],
        }
        .register(id);
    }
    api::values::Amount {
        key: "MaxSpeed",
        side_key: None,
        title: "simulated.velocity_sensor.description",
        row: "m/s",
        above: None,
        format: "%s m/s",
        min: 1,
        max: api::values::Limit::Fixed(50),
        step: 1,
        default: 10,
        clipboard: "Settings",
        slot: |s, face, _| {
            if api::Axis::of(dir_of(IVec3::from_array(face))?) != cross_axis(s) {
                return None;
            }
            Some((face, face.map(|d| 0.5 + 0.30 * d as f64)))
        },
    }
    .register_shown(VEL, |v| format!("{v} m/s"));
    api::bodies::on_tick(sensors);
}

fn invert(host: &mut dyn ServerHost, l: LevelRef, pos: [i32; 3], player: mod_api::PlayerRef) {
    if !player.may_build(host).unwrap_or(false) {
        return;
    }
    let mut s = state_at(host, l, IVec3::from_array(pos));
    if !matches!(block_of(&s), ACC | IND) {
        return;
    }
    let flipped = prop(&s, "inverted") != Some("true");
    change(&mut s, "inverted", flipped);
    let dim = host.dimension().to_owned();
    create::set_state_pub(host, &dim, pos, &s);
}

fn velocity_axis(s: &str) -> IVec3 {
    let (face, _) = axis_sign(facing_vec(s).unwrap_or(IVec3::Y));
    kinetics::unit(kinetics::gauge_axis(
        face,
        prop(s, "axis_along_first") == Some("true"),
    ))
}

fn strength(s: &str) -> i32 {
    prop(s, "strength")
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}
fn output(s: &str) -> i32 {
    if prop(s, "inverted") == Some("true") {
        15 - strength(s)
    } else {
        strength(s)
    }
}
fn change(s: &mut String, key: &str, v: impl ToString) {
    let v = v.to_string();
    if prop(s, key) != Some(&v) {
        *s = plotsrv::with_prop(s, key, &v)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Control {
    fn state_for_placement(
        &self,
        l: &dyn LevelHost,
        e: &mut mod_api::StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let mut s = l.state_string(e.state)?;
        let c = e.context;
        let face = create::direction_vec(c.face);
        let h = packager::ordered_by_nearest(c.yaw, 0.)[0];
        let name = |v| {
            let (a, b) = axis_sign(v);
            mech::facing_name(a, b)
        };
        match block_of(&s) {
            SHIFT | VEL => return Some(mech::directional_axis(l, e)),
            TRANS => change(&mut s, "axis", ["x", "y", "z"][axis_sign(face).0]),
            ACC | IND => change(&mut s, "facing", name(-h)),
            ALT => {
                change(
                    &mut s,
                    "face",
                    match face.y {
                        1 => "floor",
                        -1 => "ceiling",
                        _ => "wall",
                    },
                );
                change(&mut s, "facing", name(if face.y == 0 { face } else { -h }));
            }
            _ => return None,
        }
        Some(l.block_state_id(&s))
    }
    fn should_redstone_wire_connect_to(
        &self,
        l: &dyn LevelHost,
        e: &mut mod_api::ShouldRedstoneWireConnectToEvent,
    ) {
        let Some(s) = l.state_string(e.state) else {
            return;
        };
        let Some(dir) = e.direction else { return };
        let d = create::direction_vec(dir);
        e.connected = match block_of(&s) {
            IND => facing_vec(&s).is_some_and(|f| d == f || d == -f),
            VEL => velocity_axis(&s) == d.abs(),
            ALT | ACC | TRANS => d.y == 0,
            SHIFT => facing_vec(&s).is_some_and(|f| d.abs() == f.abs()),
            _ => false,
        };
    }
    fn is_signal_source(&self, l: &dyn LevelHost, e: &mut mod_api::IsSignalSourceEvent) {
        e.source = l
            .state_string(e.state)
            .is_some_and(|s| matches!(block_of(&s), ALT | VEL | ACC | IND));
    }
    fn block_signal(&self, l: &dyn LevelHost, e: &mut mod_api::BlockSignalEvent) {
        let Some(s) = l.state_string(e.state) else {
            return;
        };
        // Horizon gives the outward face. Java queries toward the source.
        let d = -create::direction_vec(e.face);
        let active = match block_of(&s) {
            ALT => !e.direct || d == IVec3::Y,
            VEL => {
                let axis = velocity_axis(&s);
                let sign = match prop(&s, "powered") {
                    Some("1") => 1,
                    Some("2") => -1,
                    _ => 0,
                };
                (!e.direct || axis == IVec3::Y) && d == axis * sign
            }
            IND | ACC => facing_vec(&s) == Some(d),
            _ => false,
        };
        e.signal = if active { output(&s) } else { 0 };
    }
}

// Only loaded block entities enqueue work. Drain once per dimension before the
// Rapier step so the centre and the projected normal use the same transform.
type Pending = std::collections::HashMap<String, std::collections::HashMap<[i32; 3], i32>>;
static PENDING: std::sync::LazyLock<std::sync::Mutex<Pending>> =
    std::sync::LazyLock::new(|| std::sync::Mutex::new(Pending::new()));
fn sensors(host: &mut dyn ServerHost, b: &mut api::bodies::Bodies<'_>) {
    let Some(batch) = PENDING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(b.dimension)
    else {
        return;
    };
    let (base, height) = b
        .level
        .dimension_shape(host)
        .map_or((-64, 384), |s| (s.min_y, s.height));
    for (pos, max_speed) in batch {
        let p = IVec3::from_array(pos);
        let s = state_at(host, b.level, p);
        let mut updated = s.clone();
        let center = (p.as_dvec3() + 0.5).to_array();
        let body = b.at(pos);
        let point = body.and_then(|id| b.to_world(id, center)).unwrap_or(center);
        let value = match block_of(&s) {
            ALT => (((point[1] - base as f64) / height.max(1) as f64).clamp(0., 1.) * 15.).round()
                as i32,
            VEL => {
                let v = body
                    .and_then(|id| {
                        let normal = b.direction(id, velocity_axis(&s).as_dvec3().to_array())?;
                        Some(
                            DVec3::from_array(b.velocity(id, point)).dot(DVec3::from_array(normal)),
                        )
                    })
                    .unwrap_or(0.);
                let signed = if v.abs() > 0.05 {
                    (v / max_speed as f64 * 15.).clamp(-15., 15.) as i32
                } else {
                    0
                };
                change(
                    &mut updated,
                    "powered",
                    if signed < 0 {
                        1
                    } else if signed > 0 {
                        2
                    } else {
                        0
                    },
                );
                signed.abs()
            }
            _ => continue,
        };
        change(&mut updated, "strength", value);
        if updated != s {
            create::set_state_pub(host, b.dimension, pos, &updated);
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Control {
    fn block_entity_submit(
        &self,
        host: &dyn mod_api::ClientHost,
        e: &mut mod_api::BlockEntitySubmitEvent<'_>,
    ) {
        let Some(s) = host.block_state_string(e.state) else {
            return;
        };
        render(&s, e.pos, &mut *e.draw);
        if matches!(block_of(&s), VEL | IND | ACC) {
            api::values::render(&mut *e.draw, e.pos);
        }
    }
    fn block_entity_update_tag(
        &self,
        e: &mut mod_api::BlockEntityUpdateTagEvent<'_>,
    ) -> Option<mod_api::Compound> {
        let mut tag = mod_api::Compound::default();
        for k in ["InputDelay", "MaxSpeed"] {
            if let Some(v) = e.entity.nbt.get(&k.into()) {
                tag.insert(k.into(), v.clone());
            }
        }
        Some(tag)
    }
    fn block_entity_ticks(&self, _: &dyn Host, e: &mut mod_api::BlockEntityTicksEvent<'_>) {
        e.ticks = true;
    }
    fn block_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        e: &mut mod_api::BlockEntityTickEvent<'_>,
    ) {
        *e.reply = BlockEntityTickReply::Unchanged;
        let dim = host.dimension().to_owned();
        let Some(l) = level_of(host, &dim) else {
            return;
        };
        let p = IVec3::from_array(e.pos);
        let s = state_at(host, l, p);
        let mut next = s.clone();
        let f = facing_vec(&s).unwrap_or(IVec3::NEG_Z);
        let input = |d: IVec3| {
            dir_of(d)
                .and_then(|dir| l.signal(&*host, (p + d).to_array(), dir))
                .unwrap_or(0)
                .clamp(0, 15)
        };
        let id = block_of(&s);
        match id {
            SHIFT => {
                change(&mut next, "left_powered", input(f) > 0);
                change(&mut next, "right_powered", input(-f) > 0);
            }
            TRANS => {
                let power = l
                    .best_neighbor_signal(&*host, e.pos)
                    .unwrap_or(0)
                    .clamp(0, 15);
                change(&mut next, "powered", power > 0);
                change(&mut next, "strength", power);
            }
            VEL | ALT => {
                PENDING
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .entry(dim)
                    .or_default()
                    .insert(
                        e.pos,
                        match e.entity.nbt.get(&"MaxSpeed".into()) {
                            Some(Tag::Int(v)) => (*v).clamp(1, 50),
                            _ => 10,
                        },
                    );
                return;
            }
            ACC | IND => {
                let back = input(f);
                let side = IVec3::new(-f.z, 0, f.x);
                let mut value = strength(&s);
                let nbt = &mut e.entity.nbt;
                let prev = match nbt.get(&"DelayTicks".into()) {
                    Some(Tag::Int(d)) => *d,
                    _ => 0,
                };
                let delay = match nbt.get(&"InputDelay".into()) {
                    Some(Tag::Int(v)) => (*v).clamp(if id == ACC { 2 } else { 0 }, 72000),
                    _ => 10,
                };
                let mut ticks = prev.min(delay.max(3));
                change(&mut next, "powered", back > 0);
                if id == ACC {
                    let drain = input(side) > 0 || input(-side) > 0;
                    change(&mut next, "side_powered", drain);
                    match (back > 0, drain) {
                        (true, true) => (),
                        (false, false) => ticks = 1,
                        _ if ticks >= delay => {
                            ticks = 0;
                            value = (value + if drain { -1 } else { 1 }).clamp(0, 15);
                        }
                        _ => ticks += 1,
                    }
                    change(&mut next, "strength", value);
                    let on = output(&next) > 0;
                    change(&mut next, "powering", on);
                } else {
                    if value == 0 && back == 0 {
                        ticks = 0
                    }
                    if delay == 0 {
                        if ticks > 2 {
                            ticks = 0;
                            value = back;
                        }
                    } else if ticks >= delay {
                        ticks = 0;
                        value += (back - value).signum();
                    }
                    ticks += 1;
                    change(&mut next, "strength", value);
                }
                if prev != ticks {
                    nbt.insert("DelayTicks".into(), Tag::Int(ticks));
                    *e.reply = BlockEntityTickReply::Changed;
                }
            }
            _ => return,
        }
        if next != s {
            create::set_state_pub(host, &dim, e.pos, &next);
        }
    }
}

const PARTIALS: [&str; 11] = [
    "simulated:block/directional_gearshift/barrel",
    "simulated:block/directional_gearshift/barrel_shaft",
    "simulated:block/altitude_sensor/linear_case",
    "simulated:block/altitude_sensor/linear_hand",
    "simulated:block/altitude_sensor/radial_case",
    "simulated:block/altitude_sensor/radial_hand",
    "simulated:block/altitude_sensor/indicator",
    "simulated:block/velocity_sensor/fan",
    "simulated:block/velocity_sensor/diode",
    "simulated:block/redstone_accumulator/diode",
    "simulated:block/redstone_inductor/redstone_indicator",
];

fn render(s: &str, pos: [i32; 3], draw: &mut dyn mod_api::BlockEntityDrawContext) {
    let facing = facing_vec(s).unwrap_or(IVec3::NEG_Z);
    let (fa, sign) = axis_sign(facing);
    let axis = velocity_axis(s);
    let along = prop(s, "axis_along_first") == Some("true");
    let value = output(s) as f32 / 15.;
    let light = |v: f32| {
        0xff000000 | (((0.25 + v * 0.75) * 255.) as u32) << 16 | ((v * v * 50.) as u32) << 8
    };
    let center = [0.5; 3];
    draw.push();
    match block_of(s) {
        SHIFT => {
            let mut steps = kinetics::turn_steps(kinetics::facing_turns_south(fa, sign));
            if axis.y != 0 || (fa == 1 && !along) {
                steps.push((2, 90.));
            }
            let rpm = api::kinetics::client_speed(pos);
            let left = prop(s, "left_powered") == Some("true");
            let right = prop(s, "right_powered") == Some("true");
            if left && !right {
                let phase = kinetics::phase(
                    kinetics::Kind::Shaft,
                    axis_sign(axis).0,
                    IVec3::from_array(pos),
                );
                create::turn(draw, axis.as_vec3().to_array(), center, rpm * 0.3, phase);
            }
            create::draw_model(draw, PARTIALS[0], &steps, None);
            if right && !left {
                // The two little differential shafts spin in the stationary barrel.
                let side = facing.cross(axis).as_vec3().to_array();
                create::turn(draw, side, center, rpm * 0.3, 0.);
            }
            create::draw_model(draw, PARTIALS[1], &steps, None);
            steps.push((2, 180.));
            create::draw_model(draw, PARTIALS[1], &steps, None);
            create::rest(draw);
        }
        ALT => {
            let radial = prop(s, "dial") == Some("radial");
            let model = if radial { 4 } else { 2 };
            let yaw = kinetics::facing_turns_south(fa, -sign).1;
            draw.rotate_about([0., 1., 0.], -(yaw as f32), center);
            api::draw::model(draw, PARTIALS[model]);
            draw.push();
            if radial {
                draw.rotate_about([0., 0., 1.], value * 90., center);
            } else {
                draw.translate([0., (value * 8. - 4.) / 16., 0.]);
            }
            api::draw::model(draw, PARTIALS[model + 1]);
            draw.pop();
            let attach = match prop(s, "face") {
                Some("ceiling") => 180.,
                Some("wall") => 90.,
                _ => 0.,
            };
            draw.rotate_about([-1., 0., 0.], attach, center);
            api::draw::tinted(draw, PARTIALS[6], light(value));
        }
        VEL => {
            let rev = prop(s, "powered") == Some("1");
            let front = match dir_of(facing) {
                Some(Direction::North | Direction::East) => !rev,
                Some(Direction::South | Direction::Down) => along == rev,
                Some(Direction::West) => along != rev,
                _ => rev,
            };
            let mut steps = kinetics::turn_steps(kinetics::facing_turns_up(fa, sign));
            if along == (fa != 0) {
                steps.push((1, 90.));
            }
            create::turn(
                draw,
                axis.as_vec3().to_array(),
                center,
                value * if rev { -24. } else { 24. },
                0.,
            );
            create::draw_model(draw, PARTIALS[7], &steps, None);
            create::rest(draw);
            for (i, angle) in steps {
                let mut normal = [0.; 3];
                normal[i] = 1.;
                draw.rotate_about(normal, angle, center);
            }
            api::draw::tinted(draw, PARTIALS[8], light(if front { value } else { 0. }));
            draw.rotate_about([0., 1., 0.], 180., center);
            api::draw::tinted(draw, PARTIALS[8], light(if front { 0. } else { value }));
        }
        IND | ACC => {
            let yaw = kinetics::facing_turns_south(fa, -sign).1;
            draw.rotate_about([0., 1., 0.], -(yaw as f32), center);
            // Both diode models are authored around the origin, unlike full blocks.
            draw.translate([0.5, 0., 0.5]);
            let alpha = ((1. - value.powf(1.5)) * 255.) as u32;
            api::draw::tinted(
                draw,
                PARTIALS[if block_of(s) == ACC { 9 } else { 10 }],
                (alpha << 24) | 0xffffff,
            );
        }
        _ => (),
    }
    draw.pop();
}
