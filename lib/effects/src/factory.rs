use super::buckets::is_hybrid;
use super::effect_trait::Effect;
use super::effects;
use super::spec::EffectAnchor;
use super::str_aliases::str_aliases;
use models::enums::effect_id::EffectId;

pub fn make_effect(
    id: EffectId,
    anchor: EffectAnchor,
    hit_count: Option<u8>,
    target_size: Option<[f32; 2]>,
    duration_ms: Option<u32>,
) -> Option<Box<dyn Effect>> {
    Some(match id {
        EffectId::Warp => Box::new(effects::warp::WarpEffect::new(anchor.point())),
        EffectId::Bash => Box::new(effects::bash::BashEffect::new(anchor.point())),
        EffectId::HasteUp => Box::new(effects::hasteup::HasteUpEffect::new(anchor.point())),
        EffectId::Flasher => Box::new(effects::flasher::FlasherEffect::new(anchor.point())),
        EffectId::Blessing => Box::new(effects::blessing::BlessingEffect::new(anchor.point())),
        EffectId::Endure => Box::new(effects::endure::EndureEffect::new(anchor.point())),
        EffectId::Enhance => Box::new(effects::enhance::EnhanceEffect::new(anchor.point())),
        EffectId::Entry => Box::new(effects::entry::EntryEffect::new(anchor.point())),
        EffectId::Exit => Box::new(effects::exit::ExitEffect::new(anchor.point())),
        EffectId::GlassWall => Box::new(effects::glasswall::GlasswallEffect::new(anchor.point())),
        EffectId::HealSp => Box::new(effects::healsp::HealSpEffect::new(anchor.point())),
        EffectId::Guard => Box::new(effects::guard::GuardEffect::new(
            anchor.point(),
            effects::guard::GUARD,
        )),
        EffectId::Guard3 => Box::new(effects::guard::GuardEffect::new(
            anchor.point(),
            effects::guard::GUARD3,
        )),
        EffectId::Guard2 => Box::new(effects::guard::GuardEffect::new(
            anchor.point(),
            effects::guard::GUARD2,
        )),
        EffectId::Portal => Box::new(effects::portal::PortalEffect::new(anchor.point())),
        EffectId::Portal2 => Box::new(effects::portal2::Portal2Effect::new(
            anchor.point(),
            effects::portal2::PORTAL2,
        )),
        EffectId::Portal3 => Box::new(effects::portal2::Portal2Effect::new(
            anchor.point(),
            effects::portal2::PORTAL3,
        )),
        EffectId::ReadyPortal2 => {
            Box::new(effects::portal2::ReadyPortal2Effect::new(anchor.point()))
        }
        EffectId::Portal4 => Box::new(effects::portal_wind::PortalWindEffect::new(
            anchor.point(),
            effects::portal_wind::PORTAL4,
        )),
        EffectId::Portal5 => Box::new(effects::portal_wind::PortalWindEffect::new(
            anchor.point(),
            effects::portal_wind::PORTAL5,
        )),

        EffectId::Mgdef1 | EffectId::Mgdef2 | EffectId::Mgdef3 | EffectId::Mgdef4 => {
            use effects::portal_wind as pw;
            let cfg = match id {
                EffectId::Mgdef1 => pw::MGDEF1,
                EffectId::Mgdef2 => pw::MGDEF2,
                EffectId::Mgdef3 => pw::MGDEF3,
                _ => pw::MGDEF4,
            };
            Box::new(pw::PortalWindEffect::new(anchor.point(), cfg))
        }
        EffectId::HalfSphere => Box::new(effects::attack_energy::HalfSphereEffect::new(
            anchor.point(),
        )),
        EffectId::AttackEnergy => Box::new(effects::attack_energy::AttackEnergyEffect::new(
            anchor.point(),
        )),
        EffectId::AttackEnergy2 => Box::new(effects::attack_energy::AttackEnergy2Effect::new(
            anchor.point(),
        )),
        EffectId::BigPortal => Box::new(effects::big_portal::BigPortalEffect::new(anchor.point())),
        EffectId::BigPortal2 => Box::new(effects::big_portal::BigPortalEffect::new_persistent(
            anchor.point(),
        )),
        EffectId::StormKick => Box::new(effects::storm_kick::StormKickEffect::new(
            anchor.point(),
            effects::storm_kick::STORMKICK0,
        )),
        EffectId::StormKick1 => Box::new(effects::storm_kick::StormKickEffect::new(
            anchor.point(),
            effects::storm_kick::STORMKICK1,
        )),
        EffectId::StormKick2 => Box::new(effects::storm_kick::StormKickEffect::new(
            anchor.point(),
            effects::storm_kick::STORMKICK2,
        )),
        EffectId::StormKick3 => Box::new(effects::storm_kick::StormKickEffect::new(
            anchor.point(),
            effects::storm_kick::STORMKICK3,
        )),
        EffectId::StormKick6 => Box::new(effects::storm_kick::StormKickEffect::new(
            anchor.point(),
            effects::storm_kick::STORMKICK6,
        )),
        EffectId::StormKick7 => Box::new(effects::storm_kick::StormKickEffect::new(
            anchor.point(),
            effects::storm_kick::STORMKICK7,
        )),
        EffectId::StormKick4 | EffectId::StormKick5 => Box::new(
            effects::peong_up::PeongUpEffect::new(anchor.point(), effects::peong_up::PEONGUP),
        ),
        EffectId::Peong => Box::new(effects::peong::PeongEffect::new(anchor.point())),
        EffectId::HeartCasting => Box::new(effects::heartcasting::HeartcastingEffect::new(
            anchor.point(),
        )),

        EffectId::ColorPaper => {
            Box::new(effects::colorpaper::ColorpaperEffect::new(anchor.point()))
        }

        EffectId::Gravitation => {
            Box::new(effects::gravitation::GravitationEffect::new(anchor.point()))
        }
        EffectId::ReadyPortal => Box::new(effects::ready_portal::ReadyPortalEffect::new(
            anchor.point(),
        )),
        EffectId::Teleportation => Box::new(effects::teleportation::TeleportationEffect::new(
            anchor.point(),
        )),
        EffectId::SprayPond => Box::new(effects::spraypond::SpraypondEffect::new(anchor.point())),
        EffectId::FireArrow => Box::new(effects::magic_bolt::MagicBoltEffect::new(
            anchor.point(),
            hit_count.unwrap_or(1),
            effects::magic_bolt::FIRE_ARROW,
        )),
        EffectId::FireBall => {
            let (from, to) = anchor.trail();
            Box::new(effects::fireball::FireballEffect::new(from, to))
        }
        EffectId::Yufitel => {
            let (from, to) = anchor.trail();
            Box::new(effects::yupitel::YupitelEffect::new(from, to))
        }
        EffectId::BlitzBeat => Box::new(effects::blitzbeat::BlitzbeatEffect::new(anchor.point())),
        EffectId::WaterBall => Box::new(effects::waterball::WaterballEffect::new(anchor.point())),
        EffectId::Waterfall => Box::new(effects::waterfall::WaterfallEffect::new(
            anchor.point(),
            effects::waterfall::WATERFALL,
        )),
        EffectId::Waterfall90 => Box::new(effects::waterfall::WaterfallEffect::new(
            anchor.point(),
            effects::waterfall::WATERFALL_90,
        )),
        EffectId::WaterfallSmall => Box::new(effects::waterfall::WaterfallEffect::new(
            anchor.point(),
            effects::waterfall::WATERFALL_SMALL,
        )),
        EffectId::WaterfallSmall90 => Box::new(effects::waterfall::WaterfallEffect::new(
            anchor.point(),
            effects::waterfall::WATERFALL_SMALL_90,
        )),
        EffectId::WaterfallT2 => Box::new(effects::waterfall::WaterfallEffect::new(
            anchor.point(),
            effects::waterfall::WATERFALL_T2,
        )),
        EffectId::WaterfallT290 => Box::new(effects::waterfall::WaterfallEffect::new(
            anchor.point(),
            effects::waterfall::WATERFALL_T2_90,
        )),
        EffectId::WaterfallSmallT2 => Box::new(effects::waterfall::WaterfallEffect::new(
            anchor.point(),
            effects::waterfall::WATERFALL_SMALL_T2,
        )),
        EffectId::WaterfallSmallT290 => Box::new(effects::waterfall::WaterfallEffect::new(
            anchor.point(),
            effects::waterfall::WATERFALL_SMALL_T2_90,
        )),

        EffectId::BlueFall
        | EffectId::BlueFall90
        | EffectId::FastBlueFall
        | EffectId::FastBlueFall90 => {
            let params = match id {
                EffectId::BlueFall => effects::waterfall::BLUEFALL,
                EffectId::BlueFall90 => effects::waterfall::BLUEFALL_90,
                EffectId::FastBlueFall => effects::waterfall::FASTBLUEFALL,
                _ => effects::waterfall::FASTBLUEFALL_90,
            };
            Box::new(effects::waterfall::WaterfallEffect::new(
                anchor.point(),
                params,
            ))
        }

        EffectId::Cloud => Box::new(effects::cloud::CloudEffect::new(
            anchor.point(),
            effects::cloud::CLOUD,
        )),
        EffectId::Cloud2 => Box::new(effects::cloud::CloudEffect::new(
            anchor.point(),
            effects::cloud::CLOUD2,
        )),
        EffectId::Cloud3 => Box::new(effects::cloud::CloudEffect::new(
            anchor.point(),
            effects::cloud::CLOUD3,
        )),
        EffectId::Cloud4 => Box::new(effects::cloud::CloudEffect::new(
            anchor.point(),
            effects::cloud::CLOUD4,
        )),
        EffectId::Cloud5 => Box::new(effects::cloud::CloudEffect::new(
            anchor.point(),
            effects::cloud::CLOUD5,
        )),
        EffectId::Cloud6 => Box::new(effects::cloud::CloudEffect::new(
            anchor.point(),
            effects::cloud::CLOUD6,
        )),
        EffectId::Cloud7 => Box::new(effects::cloud::CloudEffect::new(
            anchor.point(),
            effects::cloud::CLOUD7,
        )),
        EffectId::Cloud8 => Box::new(effects::cloud::CloudEffect::new(
            anchor.point(),
            effects::cloud::CLOUD8,
        )),
        EffectId::FireIvy => {
            let (from, to) = anchor.trail();
            Box::new(effects::fireivy::FireivyEffect::new(from, to))
        }
        EffectId::Detecting => Box::new(effects::detecting::DetectingEffect::new(anchor.point())),
        EffectId::TopRank => Box::new(effects::toprank::ToprankEffect::new(
            anchor.point(),
            hit_count.unwrap_or(1),
        )),
        EffectId::LockOn => Box::new(effects::lockon::LockonEffect::new(
            anchor.point(),
            target_size,
        )),
        EffectId::Party => Box::new(effects::party::PartyEffect::new(anchor.point())),
        EffectId::CurseAttack => {
            Box::new(effects::curseattack::CurseattackEffect::new(anchor.point()))
        }
        EffectId::NapalmBeat => {
            Box::new(effects::napalmbeat::NapalmBeatEffect::new(anchor.point()))
        }
        EffectId::SandWind => Box::new(effects::sandwind::SandwindEffect::new(anchor.point())),

        EffectId::HeavensDrive => Box::new(effects::heavensdrive::HeavensDriveEffect::new(
            anchor.point(),
        )),
        EffectId::Bottom => Box::new(effects::bottom_box::BottomBoxEffect::bottom(anchor.point())),
        EffectId::Bottom2 => Box::new(effects::bottom_box::BottomBoxEffect::bottom2(
            anchor.point(),
        )),
        EffectId::Cone => Box::new(effects::cone::ConeEffect::new(anchor.point())),
        EffectId::FlowerCast => {
            Box::new(effects::flowercast::FlowerCastEffect::new(anchor.point()))
        }

        EffectId::TwoHandQuicken => Box::new(
            effects::body_buff::BodyBuffEffect::new(effects::body_buff::TWOHAND_QUICKEN)
                .with_life_ms(duration_ms),
        ),
        EffectId::SpearQuicken => Box::new(
            effects::body_buff::BodyBuffEffect::new(effects::body_buff::SPEAR_QUICKEN)
                .with_life_ms(duration_ms),
        ),
        EffectId::Lkconcentration => Box::new(
            effects::body_buff::BodyBuffEffect::new(effects::body_buff::LK_CONCENTRATION)
                .with_life_ms(duration_ms),
        ),
        EffectId::Bunsinjyutsu => Box::new(
            effects::body_buff::BodyBuffEffect::new(effects::body_buff::BUNSINJYUTSU)
                .with_life_ms(duration_ms),
        ),
        EffectId::EnergyCoat => Box::new(
            effects::body_buff::BodyBuffEffect::new(effects::body_buff::ENERGY_COAT)
                .with_life_ms(duration_ms),
        ),
        EffectId::MakeBlur => Box::new(
            effects::body_buff::BodyBuffEffect::new(effects::body_buff::blur_params(hit_count))
                .with_life_ms(duration_ms),
        ),

        EffectId::QuakeBody => Box::new(effects::quakebody::QuakeBodyEffect::new(
            effects::quakebody::QUAKEBODY,
        )),
        EffectId::QuakeBody2 => Box::new(effects::quakebody::QuakeBodyEffect::new(
            effects::quakebody::QUAKEBODY2,
        )),
        EffectId::QuakeBody3 => Box::new(effects::quakebody::QuakeBodyEffect::new(
            effects::quakebody::QUAKEBODY3,
        )),
        EffectId::QuakeBody4 => Box::new(effects::quakebody::QuakeBodyEffect::new(
            effects::quakebody::QUAKEBODY4,
        )),

        EffectId::GiantBody => Box::new(effects::body_scale::BodyScaleEffect::giant_ramped()),
        EffectId::GiantBody2 => Box::new(effects::body_scale::BodyScaleEffect::giant_instant()),
        EffectId::BabyBody => Box::new(effects::body_scale::BodyScaleEffect::baby_ramped()),
        EffectId::BabyBody2 => Box::new(effects::body_scale::BodyScaleEffect::baby_instant()),
        EffectId::BabyBodyBack => Box::new(effects::body_scale::BodyScaleEffect::baby_back()),

        EffectId::JumpKick => Box::new(effects::jumpkick::JumpkickEffect::new()),
        EffectId::JumpBody => Box::new(effects::jumpbody::JumpBodyEffect::high()),
        EffectId::LandBody => Box::new(effects::jumpbody::JumpBodyEffect::land()),
        EffectId::SpinedBody => Box::new(effects::spinedbody::SpinedBodyEffect::spinedbody()),
        EffectId::SpinedBody2 => Box::new(effects::spinedbody::SpinedBodyEffect::spinedbody2()),

        EffectId::RedBody => Box::new(
            effects::body_tint::BodyTintEffect::new(effects::body_tint::REDBODY)
                .with_life_ms(duration_ms),
        ),
        EffectId::TransBlueBody => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::TRANSBLUEBODY,
        )),
        EffectId::PinkBody => Box::new(
            effects::body_tint::BodyTintEffect::new(effects::body_tint::PINKBODY)
                .with_life_ms(duration_ms),
        ),
        EffectId::LinkLight => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::LINKLIGHT,
        )),
        EffectId::MagicCrasher => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::MAGICCRASHER,
        )),
        EffectId::MagicCrasher2 => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::MAGICCRASHER2,
        )),
        EffectId::HitBody => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::HITBODY,
        )),
        EffectId::FalconAssault => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::FALCONASSAULT,
        )),

        EffectId::ChemicalBody => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::CHEMICALBODY,
        )),
        EffectId::PierceBody => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::PIERCEBODY,
        )),
        EffectId::Memorize => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::MEMORIZE,
        )),
        EffectId::DoubleCastBody => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::DOUBLECASTBODY,
        )),
        EffectId::GreenBody => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::GREENBODY,
        )),
        EffectId::Shrink => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::SHRINK,
        )),
        EffectId::RejectSword => Box::new(
            effects::body_tint::BodyTintEffect::new(effects::body_tint::REJECTSWORD)
                .with_str_overlay("sword"),
        ),

        EffectId::BlueBody => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::BLUEBODY,
        )),
        EffectId::RedLightBody => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::REDLIGHTBODY,
        )),
        EffectId::RedHit => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::REDHIT,
        )),
        EffectId::BlueHit => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::BLUEHIT,
        )),

        EffectId::MadnessBlue => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::MADNESSBLUE,
        )),
        EffectId::MadnessRed => Box::new(effects::body_tint::BodyTintEffect::new(
            effects::body_tint::MADNESSRED,
        )),

        EffectId::PressedBody => Box::new(effects::squarebody::SquareBodyEffect::pressed()),
        EffectId::KickedBody => Box::new(effects::squarebody::SquareBodyEffect::kicked()),

        EffectId::ReflectBody => Box::new(effects::multibody::MultiBodyEffect::new(
            effects::multibody::REFLECTBODY,
        )),
        EffectId::Assumptio => Box::new(
            effects::multibody::MultiBodyEffect::new(effects::multibody::ASSUMPTIO)
                .with_life_ms(duration_ms),
        ),
        EffectId::LightBlade => Box::new(effects::multibody::MultiBodyEffect::new(
            effects::multibody::LIGHTBLADE,
        )),
        EffectId::AuraBlade2 => Box::new(
            effects::multibody::MultiBodyEffect::new(effects::multibody::LIGHTSWORD)
                .with_life_ms(duration_ms),
        ),
        EffectId::DaSpace => Box::new(
            effects::multibody::MultiBodyEffect::new(effects::multibody::LIGHTSWORD)
                .with_life_ms(duration_ms),
        ),
        EffectId::UndeadBody => Box::new(
            effects::multibody::MultiBodyEffect::new(effects::multibody::UNDEADBODY)
                .with_life_ms(duration_ms),
        ),

        EffectId::AsuraBody => Box::new(effects::asurabody::AsuraBodyEffect::new()),
        EffectId::TaeReady => Box::new(effects::taeready::TaeReadyEffect::new()),
        EffectId::Ef4WayBody => Box::new(effects::ef4waybody::Ef4wayBodyEffect::new()),

        EffectId::AcidDemon => Box::new(effects::aciddemon::AcidDemonEffect::new(anchor.point())),
        EffectId::Rainbow => Box::new(effects::rainbow::RainbowEffect::new(anchor.point())),
        EffectId::Agiup => Box::new(effects::agiup::AgiUpEffect::new(anchor.point())),
        EffectId::LightSphere => Box::new(effects::light_sphere::LightSphereEffect::new(
            anchor.point(),
        )),
        EffectId::LightSphere2 => Box::new(
            effects::light_sphere::LightSphereEffect::new_persistent(anchor.point()),
        ),

        EffectId::LineLink => Box::new(effects::linelink::LinelinkEffect::new(
            anchor,
            &effects::linelink::LINELINK,
        )),
        EffectId::LineLink2 => Box::new(effects::linelink::LinelinkEffect::new(
            anchor,
            &effects::linelink::LINELINK2,
        )),
        EffectId::LineLink3 => Box::new(effects::linelink::LinelinkEffect::new(
            anchor,
            &effects::linelink::LINELINK3,
        )),

        EffectId::MapMagicZone => Box::new(effects::mapzone::MapZoneEffect::new(
            anchor.point(),
            effects::mapzone::MAP_MAGICZONE,
        )),
        EffectId::MapMagicZone2 => Box::new(effects::mapzone::MapZoneEffect::new(
            anchor.point(),
            effects::mapzone::MAP_MAGICZONE2,
        )),
        EffectId::Glow4 => Box::new(effects::mapzone::MapZoneEffect::new(
            anchor.point(),
            effects::mapzone::GLOW4,
        )),

        EffectId::Yufitelhit => Box::new(effects::yufitel_hit::YufitelHitEffect::new(
            anchor.point(),
            effects::yufitel_hit::YUFITEL_HIT,
        )),
        EffectId::Yufitel2 => Box::new(effects::yufitel_hit::YufitelHitEffect::new(
            anchor.point(),
            effects::yufitel_hit::YUFITEL2,
        )),
        EffectId::TextureFalling => Box::new(effects::texture_falling::FallingTrailEffect::new(
            anchor.point(),
            effects::texture_falling::TEXTURE_FALLING,
        )),

        EffectId::Foot
        | EffectId::Foot2
        | EffectId::Foot3
        | EffectId::Foot4
        | EffectId::Foot5
        | EffectId::Foot6 => {
            let (from, to) = anchor.trail();
            let params = match id {
                EffectId::Foot => effects::foot::FOOT,
                EffectId::Foot2 => effects::foot::FOOT2,
                EffectId::Foot3 => effects::foot::FOOT3,
                EffectId::Foot4 => effects::foot::FOOT4,
                EffectId::Foot5 => effects::foot::FOOT5,
                _ => effects::foot::FOOT6,
            };
            Box::new(effects::foot::FootEffect::new(from, to, params))
        }

        EffectId::TeiHit1 => Box::new(effects::teihit::TeihitEffect::new(
            anchor.point(),
            effects::teihit::TEIHIT1,
        )),
        EffectId::TeiHit1x => Box::new(effects::teihit::TeihitEffect::new(
            anchor.point(),
            effects::teihit::TEIHIT1X,
        )),
        EffectId::TeiHit3 => Box::new(effects::teihit::TeihitEffect::new(
            anchor.point(),
            effects::teihit::TEIHIT3,
        )),
        EffectId::TeiHit2 => {
            let (from, to) = anchor.trail();
            Box::new(effects::teihit::TeiHit2Effect::new(
                from,
                to,
                effects::teihit::TEIHIT2,
            ))
        }
        EffectId::BackStap => {
            let (from, to) = anchor.trail();
            Box::new(effects::teihit::TeiHit2Effect::new(
                from,
                to,
                effects::teihit::BACKSTAP,
            ))
        }

        EffectId::HpTime => Box::new(effects::particle_up::ParticleUpEffect::new(
            anchor.point(),
            effects::particle_up::HPTIME,
        )),
        EffectId::SpTime => Box::new(effects::particle_up::ParticleUpEffect::new(
            anchor.point(),
            effects::particle_up::SPTIME,
        )),
        EffectId::Hated => Box::new(effects::particle_up::ParticleUpEffect::new(
            anchor.point(),
            effects::particle_up::HATED,
        )),
        EffectId::Hated2 => Box::new(effects::particle_up::ParticleUpEffect::new(
            anchor.point(),
            effects::particle_up::HATED2,
        )),
        EffectId::SmaReady => Box::new(effects::particle_up::ParticleUpEffect::new(
            anchor.point(),
            effects::particle_up::SMAREADY,
        )),
        EffectId::SprinkleSand => Box::new(effects::particle_up::ParticleUpEffect::new(
            anchor.point(),
            effects::particle_up::SPRINKLESAND,
        )),

        EffectId::HitTexture => Box::new(effects::effect_texture::EffectTextureEffect::new(
            anchor.point(),
            effects::effect_texture::HITTEXTURE,
        )),

        EffectId::TarotCard1 => Box::new(effects::tarot_card::TarotCardEffect::new(
            anchor.point(),
            effects::tarot_card::tarot_params(0),
        )),
        EffectId::TarotCard2 => Box::new(effects::tarot_card::TarotCardEffect::new(
            anchor.point(),
            effects::tarot_card::tarot_params(1),
        )),
        EffectId::TarotCard3 => Box::new(effects::tarot_card::TarotCardEffect::new(
            anchor.point(),
            effects::tarot_card::tarot_params(2),
        )),
        EffectId::TarotCard4 => Box::new(effects::tarot_card::TarotCardEffect::new(
            anchor.point(),
            effects::tarot_card::tarot_params(3),
        )),
        EffectId::TarotCard5 => Box::new(effects::tarot_card::TarotCardEffect::new(
            anchor.point(),
            effects::tarot_card::tarot_params(4),
        )),
        EffectId::TarotCard6 => Box::new(effects::tarot_card::TarotCardEffect::new(
            anchor.point(),
            effects::tarot_card::tarot_params(5),
        )),
        EffectId::TarotCard7 => Box::new(effects::tarot_card::TarotCardEffect::new(
            anchor.point(),
            effects::tarot_card::tarot_params(6),
        )),
        EffectId::TarotCard8 => Box::new(effects::tarot_card::TarotCardEffect::new(
            anchor.point(),
            effects::tarot_card::tarot_params(7),
        )),
        EffectId::TarotCard9 => Box::new(effects::tarot_card::TarotCardEffect::new(
            anchor.point(),
            effects::tarot_card::tarot_params(8),
        )),
        EffectId::TarotCard10 => Box::new(effects::tarot_card::TarotCardEffect::new(
            anchor.point(),
            effects::tarot_card::tarot_params(9),
        )),
        EffectId::TarotCard11 => Box::new(effects::tarot_card::TarotCardEffect::new(
            anchor.point(),
            effects::tarot_card::tarot_params(10),
        )),
        EffectId::TarotCard12 => Box::new(effects::tarot_card::TarotCardEffect::new(
            anchor.point(),
            effects::tarot_card::tarot_params(11),
        )),
        EffectId::TarotCard13 => Box::new(effects::tarot_card::TarotCardEffect::new(
            anchor.point(),
            effects::tarot_card::tarot_params(12),
        )),
        EffectId::TarotCard14 => Box::new(effects::tarot_card::TarotCardEffect::new(
            anchor.point(),
            effects::tarot_card::tarot_params(13),
        )),
        EffectId::NpcSlowCast => Box::new(effects::tarot_card::TarotCardEffect::new(
            anchor.point(),
            effects::tarot_card::NPC_SLOWCAST,
        )),

        EffectId::Blind => Box::new(effects::fullscreen_overlay::FullscreenOverlayEffect::new(
            anchor.point(),
            effects::fullscreen_overlay::BLIND,
        )),
        EffectId::Devil1 => Box::new(effects::fullscreen_overlay::FullscreenOverlayEffect::new(
            anchor.point(),
            effects::fullscreen_overlay::devil(1),
        )),
        EffectId::Devil2 => Box::new(effects::fullscreen_overlay::FullscreenOverlayEffect::new(
            anchor.point(),
            effects::fullscreen_overlay::devil(2),
        )),
        EffectId::Devil3 => Box::new(effects::fullscreen_overlay::FullscreenOverlayEffect::new(
            anchor.point(),
            effects::fullscreen_overlay::devil(3),
        )),
        EffectId::Devil4 => Box::new(effects::fullscreen_overlay::FullscreenOverlayEffect::new(
            anchor.point(),
            effects::fullscreen_overlay::devil(4),
        )),
        EffectId::Devil5 => Box::new(effects::fullscreen_overlay::FullscreenOverlayEffect::new(
            anchor.point(),
            effects::fullscreen_overlay::devil(5),
        )),
        EffectId::Devil6 => Box::new(effects::fullscreen_overlay::FullscreenOverlayEffect::new(
            anchor.point(),
            effects::fullscreen_overlay::devil(6),
        )),
        EffectId::Devil7 => Box::new(effects::fullscreen_overlay::FullscreenOverlayEffect::new(
            anchor.point(),
            effects::fullscreen_overlay::devil(7),
        )),
        EffectId::Devil8 => Box::new(effects::fullscreen_overlay::FullscreenOverlayEffect::new(
            anchor.point(),
            effects::fullscreen_overlay::devil(8),
        )),
        EffectId::Devil9 => Box::new(effects::fullscreen_overlay::FullscreenOverlayEffect::new(
            anchor.point(),
            effects::fullscreen_overlay::devil(9),
        )),
        EffectId::Devil10 => Box::new(effects::fullscreen_overlay::FullscreenOverlayEffect::new(
            anchor.point(),
            effects::fullscreen_overlay::devil(10),
        )),
        EffectId::DevilRed => Box::new(effects::fullscreen_overlay::FullscreenOverlayEffect::new(
            anchor.point(),
            effects::fullscreen_overlay::DEVIL_RED,
        )),
        EffectId::Poison => Box::new(effects::fullscreen_overlay::FullscreenOverlayEffect::new(
            anchor.point(),
            effects::fullscreen_overlay::POISON,
        )),
        EffectId::Bleeding => Box::new(effects::fullscreen_overlay::FullscreenOverlayEffect::new(
            anchor.point(),
            effects::fullscreen_overlay::BLEEDING,
        )),
        EffectId::CrystalBlue => {
            Box::new(effects::fullscreen_overlay::FullscreenOverlayEffect::new(
                anchor.point(),
                effects::fullscreen_overlay::CRYSTAL_BLUE,
            ))
        }

        EffectId::TempOk => Box::new(effects::temp_result::TempResultEffect::new(
            anchor.point(),
            effects::temp_result::TEMP_OK,
        )),
        EffectId::TempFail => Box::new(effects::temp_result::TempResultEffect::new(
            anchor.point(),
            effects::temp_result::TEMP_FAIL,
        )),

        EffectId::ItemLight => Box::new(effects::forest_light::ForestLightEffect::new(
            anchor.point(),
            effects::forest_light::ITEM_LIGHT,
        )),
        EffectId::ForestLight => Box::new(effects::forest_light::ForestLightEffect::new(
            anchor.point(),
            effects::forest_light::FORESTLIGHT,
        )),
        EffectId::ForestLight2 => Box::new(effects::forest_light::ForestLightEffect::new(
            anchor.point(),
            effects::forest_light::FORESTLIGHT2,
        )),
        EffectId::ForestLight3 => Box::new(effects::forest_light::ForestLightEffect::new(
            anchor.point(),
            effects::forest_light::FORESTLIGHT3,
        )),
        EffectId::ForestLight4 => Box::new(effects::forest_light::ForestLightEffect::new(
            anchor.point(),
            effects::forest_light::FORESTLIGHT4,
        )),

        EffectId::Wink => {
            let (from, to) = anchor.trail();
            Box::new(effects::wink::WinkEffect::new(
                from,
                to,
                effects::wink::WINK,
            ))
        }
        EffectId::Fvoice => {
            let (from, to) = anchor.trail();
            Box::new(effects::wink::WinkEffect::new(
                from,
                to,
                effects::wink::FVOICE,
            ))
        }

        EffectId::Ghost => Box::new(effects::ghost::GhostEffect::new(
            anchor.point(),
            effects::ghost::GHOST,
        )),
        EffectId::Bat => Box::new(effects::ghost::GhostEffect::new(
            anchor.point(),
            effects::ghost::BAT,
        )),
        EffectId::Bat2 => Box::new(effects::ghost::GhostEffect::new(
            anchor.point(),
            effects::ghost::BAT2,
        )),

        EffectId::Twilight1 | EffectId::Twilight2 | EffectId::Twilight3 => {
            use effects::twilight as tw;
            let params = match id {
                EffectId::Twilight1 => tw::TWILIGHT1,
                EffectId::Twilight2 => tw::TWILIGHT2,
                _ => tw::TWILIGHT3,
            };
            Box::new(tw::TwilightEffect::new(anchor.point(), params))
        }

        EffectId::TripleAttack | EffectId::TripleAttack2 | EffectId::TripleAttack3 => {
            let (from, to) = anchor.trail();
            let params = match id {
                EffectId::TripleAttack => effects::tripleattack::TRIPLEATTACK,
                EffectId::TripleAttack2 => effects::tripleattack::TRIPLEATTACK2,
                _ => effects::tripleattack::TRIPLEATTACK3,
            };
            Box::new(effects::tripleattack::TripleAttackEffect::new(
                from, to, params,
            ))
        }

        EffectId::SphereWind | EffectId::SphereWind2 | EffectId::SphereWind3 | EffectId::Baby => {
            let params = match id {
                EffectId::SphereWind => effects::spherewind::SPHEREWIND,
                EffectId::SphereWind2 => effects::spherewind::SPHEREWIND2,
                EffectId::SphereWind3 => effects::spherewind::SPHEREWIND3,
                _ => effects::spherewind::BABY,
            };
            Box::new(effects::spherewind::SpherewindEffect::new(
                anchor.point(),
                params,
            ))
        }

        EffectId::M02 => Box::new(effects::m_ef02::MEf02Effect::new(anchor.point())),
        EffectId::Kaizel => Box::new(effects::slash::SlashEffect::new(
            anchor.point(),
            effects::slash::KAIZEL,
        )),
        EffectId::StopEffect => Box::new(effects::slash::SlashEffect::new(
            anchor.point(),
            effects::slash::STOPEFFECT,
        )),
        EffectId::Angel2 | EffectId::Angel3 => {
            use effects::super_angel as sa;
            let params = if id == EffectId::Angel2 {
                sa::ANGEL2
            } else {
                sa::ANGEL3
            };
            Box::new(sa::SuperAngelEffect::new(anchor.point(), params))
        }

        EffectId::FrostDiver => {
            let (from, to) = anchor.trail();
            Box::new(effects::frost_diver::FrostDiverEffect::new(
                from,
                to,
                effects::frost_diver::FROSTDIVER,
            ))
        }
        EffectId::FrostDiver2 => {
            let p = anchor.point();
            Box::new(effects::frost_diver::FrostDiverEffect::new(
                p,
                p,
                effects::frost_diver::FROSTDIVER2,
            ))
        }
        EffectId::Grimtooth => {
            let (from, to) = anchor.trail();
            Box::new(effects::grimtooth::GrimToothEffect::new(from, to))
        }
        EffectId::GrimtoothAtk => Box::new(effects::grimtooth_atk::GrimToothAtkEffect::new(
            anchor.point(),
        )),
        EffectId::EarthSpike => Box::new(effects::earthspike::EarthSpikeEffect::new(
            anchor.point(),
            effects::earthspike::EARTHSPIKE,
        )),
        EffectId::Electric => Box::new(effects::electric::ElectricEffect::new_ring(anchor.point())),
        EffectId::Electric2 => {
            let (from, to) = anchor.trail();
            Box::new(effects::electric::ElectricEffect::new_aimed(from, to))
        }
        EffectId::HitLine | EffectId::HitLine2 => {
            let tint = if id == EffectId::HitLine2 {
                effects::hit_line::BounceTint::RedTail
            } else {
                effects::hit_line::BounceTint::Warm
            };
            Box::new(effects::hit_line::HitLineBounceEffect::new(
                anchor.point(),
                tint,
                id == EffectId::HitLine2,
            ))
        }
        EffectId::HitLine3
        | EffectId::HitLine4
        | EffectId::HitLine5
        | EffectId::HitLine6
        | EffectId::HitLine7 => {
            let (anchor_pos, aim) = anchor.trail();
            let params = match id {
                EffectId::HitLine3 => effects::hit_line::HITLINE3,
                EffectId::HitLine4 => effects::hit_line::HITLINE4,
                EffectId::HitLine5 => effects::hit_line::HITLINE5,
                EffectId::HitLine6 => effects::hit_line::HITLINE6,
                _ => effects::hit_line::HITLINE7,
            };
            Box::new(effects::hit_line::HitLineEffect::new(
                anchor_pos, params, aim,
            ))
        }
        EffectId::Hyousensou => Box::new(effects::earthspike::EarthSpikeEffect::new(
            anchor.point(),
            effects::earthspike::HYOUSENSOU,
        )),
        EffectId::IceWall => Box::new(effects::icewall::IceWallEffect::new(anchor.point())),
        EffectId::SoulStrike => {
            let (from, to) = anchor.trail();
            Box::new(effects::soul_strike::SoulStrikeEffect::new(
                from,
                to,
                hit_count.unwrap_or(1),
            ))
        }
        EffectId::SoulStrike2 => {
            let (from, to) = anchor.trail();
            Box::new(effects::soul_strike::SoulStrikeEffect::with_sprite(
                from,
                to,
                hit_count.unwrap_or(1),
                effects::soul_strike::SOUL_STRIKE2_SPRITE,
            ))
        }
        EffectId::SoulBreaker => {
            let (from, to) = anchor.trail();
            Box::new(effects::soul_breaker::SoulBreakerEffect::new_directed(
                from, to,
            ))
        }
        EffectId::SoulBreaker2 => Box::new(effects::soul_breaker::SoulBreakerEffect::new_radial(
            anchor.point(),
        )),
        EffectId::BloodDrain => {
            let (from, to) = anchor.trail();
            Box::new(effects::energy_drain::DrainEffect::new(
                from,
                to,
                effects::energy_drain::BLOOD_DRAIN,
            ))
        }
        EffectId::EnergyDrain => {
            let (from, to) = anchor.trail();
            Box::new(effects::energy_drain::DrainEffect::new(
                from,
                to,
                effects::energy_drain::ENERGY_DRAIN,
            ))
        }
        EffectId::EnergyDrain2 => {
            let (from, to) = anchor.trail();
            Box::new(effects::energy_drain::DrainEffect::new(
                from,
                to,
                effects::energy_drain::ENERGY_DRAIN2,
            ))
        }
        EffectId::EnergyDrain3 => {
            let (from, to) = anchor.trail();
            Box::new(effects::energy_drain::DrainEffect::new(
                from,
                to,
                effects::energy_drain::ENERGY_DRAIN3,
            ))
        }
        EffectId::MagnumBreak => Box::new(effects::magnum_break::MagnumBreakEffect::new(
            anchor.point(),
        )),
        EffectId::Magnum2 => Box::new(effects::dome_ring::MagnumSpiralEffect::new(anchor.point())),
        EffectId::GiExplosion => {
            Box::new(effects::dome_ring::GiExplosionEffect::new(anchor.point()))
        }

        EffectId::ThunderStorm2 => Box::new(effects::thunderstorm2::Thunderstorm2Effect::new(
            anchor.point(),
        )),

        // Potion / Slim Potion Pitcher throw a level-dependent potion icon; the
        // caller passes the potion index through `hit_count`.
        EffectId::ThrowItem2 => {
            let (from, to) = anchor.trail();
            use effects::throw_item as ti;
            let params = ti::potion_throw_params(hit_count.unwrap_or(1));
            Box::new(ti::ThrowItemEffect::new(from, to, &[params]))
        }

        EffectId::ThrowItem
        | EffectId::ThrowItem3
        | EffectId::ThrowItem4
        | EffectId::ThrowItem5
        | EffectId::ThrowItem6
        | EffectId::ThrowItem7
        | EffectId::ThrowItem8
        | EffectId::ThrowItem9
        | EffectId::ThrowItem10 => {
            let (from, to) = anchor.trail();
            use effects::throw_item as ti;
            let variants: &[ti::ThrowItemParams] = match id {
                EffectId::ThrowItem => &[ti::THROW_BOTTLES],
                EffectId::ThrowItem3 => &[ti::THROW_STONE],
                EffectId::ThrowItem4 => &[ti::THROW_MOLOTOV],
                EffectId::ThrowItem5 => &[ti::THROW_ITEM4],
                EffectId::ThrowItem6 => &[ti::THROW_ITEM6],
                EffectId::ThrowItem7 => &[ti::THROW_ITEM7],
                EffectId::ThrowItem8 => &[ti::THROW_ITEM8],
                EffectId::ThrowItem9 => &[ti::THROW_ITEM9],
                _ => &[ti::THROW_COIN],
            };
            Box::new(ti::ThrowItemEffect::new(from, to, variants))
        }

        EffectId::RgCoin | EffectId::RgCoin2 | EffectId::RgCoin3 | EffectId::Intimidate => {
            use effects::rg_coin as rc;
            let params = match id {
                EffectId::RgCoin => rc::RG_COIN,
                EffectId::RgCoin2 => rc::RG_COIN2,
                EffectId::RgCoin3 => rc::RG_COIN3,
                _ => rc::INTIMIDATE,
            };
            Box::new(rc::RgCoinEffect::new(anchor.point(), params))
        }

        EffectId::Tanji
        | EffectId::Tanji2
        | EffectId::AlAttack1
        | EffectId::AlAttack2
        | EffectId::AlAttack3
        | EffectId::AlAttack4
        | EffectId::ShieldBoomerang
        | EffectId::ShieldBoomerang2
        | EffectId::ShieldBoomerang3 => {
            let (from, to) = anchor.trail();
            use effects::cloud_projectile as cp;
            if id == EffectId::ShieldBoomerang3 {
                return Some(Box::new(cp::CloudProjectileEffect::new_spray(
                    to,
                    cp::SHIELDBOOMERANG3,
                )));
            }
            let params = match id {
                EffectId::Tanji => cp::TANJI,
                EffectId::Tanji2 => cp::TANJI2,
                EffectId::AlAttack1 => cp::ALATTACK1,
                EffectId::AlAttack2 => cp::ALATTACK2,
                EffectId::AlAttack3 => cp::ALATTACK3,
                EffectId::AlAttack4 => cp::ALATTACK4,
                EffectId::ShieldBoomerang => cp::SHIELDBOOMERANG,
                _ => cp::SHIELDBOOMERANG2,
            };
            Box::new(cp::CloudProjectileEffect::new(
                from,
                to,
                hit_count.unwrap_or(0),
                params,
            ))
        }

        EffectId::Slim | EffectId::Slim2 | EffectId::Slim3 | EffectId::Pressure => {
            let impact = match anchor {
                EffectAnchor::Trail { to, .. } => to,
                EffectAnchor::Point(p) => p,
            };
            use effects::pressure as pr;
            let params = match id {
                EffectId::Slim => pr::SLIM,
                EffectId::Slim2 => pr::SLIM2,
                EffectId::Slim3 => pr::SLIM3,
                _ => pr::PRESSURE,
            };
            Box::new(pr::PressureEffect::new(impact, params))
        }

        EffectId::ChemicalProtection => Box::new(effects::chemical::ChemicalEffect::new(
            anchor.point(),
            effects::chemical::CHEMICALPROTECTION,
        )),
        EffectId::MgAttack2 => Box::new(effects::chemical::ChemicalEffect::new(
            anchor.point(),
            effects::chemical::MGATTACK2,
        )),
        EffectId::Chemical2
        | EffectId::Chemical2Dash
        | EffectId::Chemical3
        | EffectId::Chemical4
        | EffectId::Smatk1
        | EffectId::Smatk2
        | EffectId::Smatk3
        | EffectId::Smatk4 => {
            let (from, to) = anchor.trail();
            use effects::chemical as ch;
            let params = match id {
                EffectId::Chemical2 => ch::CHEMICAL2,
                EffectId::Chemical2Dash => ch::CHEMICAL2DASH,
                EffectId::Chemical3 => ch::CHEMICAL3,
                EffectId::Chemical4 => ch::CHEMICAL4,
                EffectId::Smatk1 => ch::SMATK1,
                EffectId::Smatk2 => ch::SMATK2,
                EffectId::Smatk3 => ch::SMATK3,
                _ => ch::SMATK4,
            };
            Box::new(ch::ChemicalEffect::new_dir(from, to, params))
        }

        EffectId::Stin | EffectId::Stin2 | EffectId::Stin4 | EffectId::Stin5 => {
            let (from, to) = anchor.trail();
            use effects::stin as st;
            let params = match id {
                EffectId::Stin => st::STIN,
                EffectId::Stin2 => st::STIN2,
                EffectId::Stin5 => st::STIN5,
                _ => st::STIN4,
            };
            Box::new(st::StinEffect::new(from, to, params))
        }

        EffectId::Sma | EffectId::Stin3 => {
            let (from, to) = anchor.trail();
            let kind = if matches!(id, EffectId::Stin3) {
                effects::sma::SmaKind::Particles
            } else {
                effects::sma::SmaKind::Bands
            };
            Box::new(effects::sma::SmaEffect::new(from, to, kind))
        }
        EffectId::Sma2 => Box::new(effects::sma::Sma2Effect::new(anchor.point())),
        EffectId::Sma3 => Box::new(effects::particle_up::ParticleUpEffect::new(
            anchor.point(),
            effects::particle_up::SMA3,
        )),

        EffectId::Sight => Box::new(effects::sight::OrbitEffect::new(
            anchor.point(),
            effects::sight::SIGHT,
        )),
        EffectId::Ruwach => Box::new(effects::sight::OrbitEffect::new(
            anchor.point(),
            effects::sight::RUWACH,
        )),
        EffectId::Sight2 => Box::new(effects::sight::OrbitEffect::new(
            anchor.point(),
            effects::sight::SIGHT2,
        )),

        EffectId::IncAgility => Box::new(effects::status_up::StatusUpEffect::new(
            anchor.point(),
            effects::status_up::INCAGILITY,
        )),
        EffectId::DecAgility => Box::new(effects::status_up::StatusUpEffect::new(
            anchor.point(),
            effects::status_up::DECAGILITY,
        )),
        EffectId::IncAgiDex => Box::new(effects::status_up::StatusUpEffect::new(
            anchor.point(),
            effects::status_up::INCAGIDEX,
        )),

        EffectId::Hit1 => {
            let (from, to) = anchor.trail();
            Box::new(effects::hit::HitEffect::new_with_endpoints(
                from,
                to,
                effects::hit::HIT1,
            ))
        }
        EffectId::Hit2 => Box::new(effects::hit2::Hit2Effect::new(anchor.point())),
        EffectId::Hit3 => {
            let (from, to) = anchor.trail();
            Box::new(effects::hit::HitEffect::new_with_endpoints(
                from,
                to,
                effects::hit::HIT3,
            ))
        }
        EffectId::Hit4 => {
            let (from, to) = anchor.trail();
            Box::new(effects::hit::HitEffect::new_with_endpoints(
                from,
                to,
                effects::hit::HIT4,
            ))
        }
        EffectId::Hit5 => Box::new(effects::hit5_6::HitCrossEffect::new(
            anchor.point(),
            effects::hit5_6::HIT5,
        )),
        EffectId::Hit6 => Box::new(effects::hit5_6::HitCrossEffect::new(
            anchor.point(),
            effects::hit5_6::HIT6,
        )),
        EffectId::SonicBlowHit => {
            let (from, to) = anchor.trail();
            Box::new(effects::sonicblowhit::SonicBlowHitEffect::new_with_trail(
                from, to,
            ))
        }
        EffectId::CartRevolution => Box::new(effects::cartrevolution::CartRevolutionEffect::new(
            anchor.point(),
        )),
        EffectId::Barrier => Box::new(effects::barrier::BarrierEffect::new(anchor.point())),
        EffectId::Banjjakii => Box::new(effects::banjjakii::BanjjakiiEffect::new(anchor.point())),
        EffectId::Sphere => Box::new(effects::orbit_burst::SphereEffect::new(anchor.point())),
        EffectId::RemoveTrap => {
            Box::new(effects::orbit_burst::RemoveTrapEffect::new(anchor.point()))
        }
        EffectId::TurnUndead => {
            Box::new(effects::turnundead::TurnUndeadEffect::new(anchor.point()))
        }
        EffectId::FirePillarOn => Box::new(effects::firepillaron::FirePillarOnEffect::new(
            anchor.point(),
        )),
        EffectId::HitDark | EffectId::DarkAttack => {
            Box::new(effects::hitdark::HitDarkEffect::new(anchor.point()))
        }
        EffectId::SpearBmr => {
            let (from, to) = anchor.trail();
            Box::new(effects::spearbmr::SpearBmrEffect::new(from, to))
        }
        EffectId::WaterBall2 => {
            let (from, to) = anchor.trail();
            Box::new(effects::waterball2::WaterBall2Effect::new(from, to))
        }

        EffectId::GlassWall2 => {
            Box::new(effects::glasswall2::Glasswall2Effect::new(anchor.point()))
        }
        EffectId::Providence => {
            Box::new(effects::providence::ProvidenceEffect::new(anchor.point()))
        }
        EffectId::MapPillar => Box::new(effects::mappillar::MappillarEffect::new(
            anchor.point(),
            effects::mappillar::MAPPILLAR,
        )),
        EffectId::MapPillar2 => Box::new(effects::mappillar::MappillarEffect::new(
            anchor.point(),
            effects::mappillar::MAPPILLAR2,
        )),
        EffectId::MapPillar3 => Box::new(effects::mappillar::MappillarEffect::new(
            anchor.point(),
            effects::mappillar::MAPPILLAR3,
        )),
        EffectId::MapPillar4 => Box::new(effects::mappillar::MappillarEffect::new(
            anchor.point(),
            effects::mappillar::MAPPILLAR4,
        )),
        EffectId::Kouenka => Box::new(effects::kouenka::KouenkaEffect::new(anchor.point())),
        EffectId::Napalmvalcan => Box::new(effects::napalmvalcan::NapalmValcanEffect::new(
            anchor.point(),
        )),
        EffectId::StormGust => Box::new(effects::stormgust::StormgustEffect::new(anchor.point())),
        EffectId::BottomSanc => Box::new(
            effects::bottom_sanctuary_pillar::BottomSanctuaryPillarEffect::new(anchor.point()),
        ),
        EffectId::WarpZone => Box::new(effects::warp_zone::WarpZoneEffect::new(
            anchor.point(),
            effects::warp_zone::PARAMS_BURST,
        )),
        EffectId::WarpZone2 => Box::new(effects::warp_zone::WarpZoneEffect::new(
            anchor.point(),
            effects::warp_zone::PARAMS_SUSTAINED,
        )),
        EffectId::LandProtector => Box::new(effects::volcano::VolcanoEffect::new(
            anchor.point(),
            effects::volcano::LANDPROTECTOR,
        )),
        EffectId::Volcano => Box::new(effects::volcano::VolcanoEffect::new(
            anchor.point(),
            effects::volcano::VOLCANO,
        )),
        EffectId::Deluge => Box::new(effects::volcano::VolcanoEffect::new(
            anchor.point(),
            effects::volcano::DELUGE,
        )),
        EffectId::ViolentGale => Box::new(effects::volcano::VolcanoEffect::new(
            anchor.point(),
            effects::volcano::VIOLENTGALE,
        )),
        EffectId::Ganbantein => Box::new(effects::volcano::VolcanoEffect::new(
            anchor.point(),
            effects::volcano::GANBANTEIN,
        )),
        EffectId::GumGang3 => Box::new(effects::volcano::VolcanoEffect::new(
            anchor.point(),
            effects::volcano::GUMGANG3,
        )),
        EffectId::GumGang2 => Box::new(effects::gumgang2::Gumgang2Effect::new(anchor.point())),
        EffectId::GumGang => Box::new(effects::gumgang::GumGangEffect::new(
            anchor.point(),
            effects::gumgang::GUMGANG,
        )),
        EffectId::SteelBody => Box::new(effects::gumgang::GumGangEffect::new(
            anchor.point(),
            effects::gumgang::STEELBODY,
        )),
        EffectId::GumGangNpc => Box::new(effects::gumgang::GumGangEffect::new(
            anchor.point(),
            effects::gumgang::GUMGANGNPC,
        )),
        EffectId::DoubleGumGang => Box::new(effects::gumgang::GumGangEffect::new(
            anchor.point(),
            effects::gumgang::DOUBLE_RED,
        )),
        EffectId::DoubleGumGang2 => Box::new(effects::gumgang::GumGangEffect::new(
            anchor.point(),
            effects::gumgang::DOUBLE_WHITE,
        )),
        EffectId::DoubleGumGang3 => Box::new(effects::gumgang::GumGangEffect::new(
            anchor.point(),
            effects::gumgang::DOUBLE_BLUE,
        )),

        EffectId::Defender => Box::new(effects::defender::DefenderEffect::new(
            anchor.point(),
            effects::defender::DEFENDER,
        )),
        EffectId::ReflectShield => Box::new(effects::defender::DefenderEffect::new(
            anchor.point(),
            effects::defender::REFLECTSHIELD,
        )),

        EffectId::Damage1 | EffectId::Damage12 => {
            Box::new(effects::damage_number_effect::DamageNumberEffect::new(
                effects::damage_number_effect::DAMAGE1,
            ))
        }
        EffectId::Damage13 => Box::new(effects::damage_number_effect::DamageNumberEffect::new(
            effects::damage_number_effect::DAMAGE1_3,
        )),

        EffectId::GreenNumber => Box::new(effects::damage_number_effect::DamageNumberEffect::new(
            effects::damage_number_effect::GREEN_NUMBER,
        )),
        EffectId::BlueNumber => Box::new(effects::damage_number_effect::DamageNumberEffect::new(
            effects::damage_number_effect::BLUE_NUMBER,
        )),
        EffectId::RedNumber => Box::new(effects::damage_number_effect::DamageNumberEffect::new(
            effects::damage_number_effect::RED_NUMBER,
        )),
        EffectId::PurpleNumber => Box::new(effects::damage_number_effect::DamageNumberEffect::new(
            effects::damage_number_effect::PURPLE_NUMBER,
        )),
        EffectId::BlackNumber => Box::new(effects::damage_number_effect::DamageNumberEffect::new(
            effects::damage_number_effect::BLACK_NUMBER,
        )),
        EffectId::WhiteNumber => Box::new(effects::damage_number_effect::DamageNumberEffect::new(
            effects::damage_number_effect::WHITE_NUMBER,
        )),
        EffectId::YellowNumber => Box::new(effects::damage_number_effect::DamageNumberEffect::new(
            effects::damage_number_effect::YELLOW_NUMBER,
        )),
        EffectId::PinkNumber => Box::new(effects::damage_number_effect::DamageNumberEffect::new(
            effects::damage_number_effect::PINK_NUMBER,
        )),

        EffectId::Heal => Box::new(effects::heal::HealEffect::new(
            anchor.point(),
            &effects::heal::HEAL,
        )),
        EffectId::Heal2 => Box::new(effects::heal::HealEffect::new(
            anchor.point(),
            &effects::heal::HEAL2,
        )),
        EffectId::Heal3 => Box::new(effects::heal::HealEffect::new(
            anchor.point(),
            &effects::heal::SMDEF,
        )),
        EffectId::Heal4 => Box::new(effects::heal::HealEffect::new(
            anchor.point(),
            &effects::heal::HEAL4,
        )),

        EffectId::AbsorbSpirits => Box::new(effects::heal::HealEffect::new(
            anchor.point(),
            &effects::heal::ABSORBSPIRITS,
        )),
        EffectId::Exit2 => Box::new(effects::heal::HealEffect::new(
            anchor.point(),
            &effects::heal::EXIT2,
        )),
        EffectId::Entry2 => Box::new(effects::heal::HealEffect::new(
            anchor.point(),
            &effects::heal::ENTRY2,
        )),
        EffectId::Smdef => Box::new(effects::heal::HealEffect::new(
            anchor.point(),
            &effects::heal::SMDEF,
        )),
        EffectId::Teleportation2 => Box::new(effects::heal::HealEffect::new(
            anchor.point(),
            &effects::heal::TELEPORTATION2,
        )),
        EffectId::WindBuff => Box::new(effects::casting_ring::CastingRingEffect::new(
            anchor.point(),
            effects::casting_ring::MAP_AURA,
        )),

        EffectId::Wind => Box::new(effects::wind::WindEffect::new(anchor.point())),

        EffectId::Bash3d => Box::new(effects::bash3d::Bash3dEffect::new(
            anchor.point(),
            effects::bash3d::BASH3D,
        )),
        EffectId::Bash3d2 => Box::new(effects::bash3d::Bash3dEffect::new(
            anchor.point(),
            effects::bash3d::BASH3D2,
        )),
        EffectId::Bash3d3 => Box::new(effects::bash3d::Bash3dEffect::new(
            anchor.point(),
            effects::bash3d::BASH3D3,
        )),
        EffectId::Bash3d4 => Box::new(effects::bash3d::Bash3dEffect::new(
            anchor.point(),
            effects::bash3d::BASH3D4,
        )),
        EffectId::Bash3d5 => Box::new(effects::bash3d::Bash3dEffect::new(
            anchor.point(),
            effects::bash3d::BASH3D5,
        )),
        EffectId::TrueSight => Box::new(effects::bash3d::Bash3dEffect::new(
            anchor.point(),
            effects::bash3d::TRUESIGHT,
        )),

        EffectId::Level99 => Box::new(effects::casting_ring::CastingRingEffect::new(
            anchor.point(),
            effects::casting_ring::LV99,
        )),
        EffectId::Level995 => Box::new(effects::casting_ring::CastingRingEffect::new(
            anchor.point(),
            effects::casting_ring::LV99,
        )),
        EffectId::Level992 | EffectId::Level996 => {
            Box::new(effects::floor_aura::FloorAuraEffect::new(
                anchor.point(),
                effects::floor_aura::LV99_BLUE,
            ))
        }
        EffectId::Level993 => Box::new(effects::sparkle_column::SparkleColumnEffect::new(
            anchor.point(),
            effects::sparkle_column::FREEZING,
        )),
        EffectId::Level994 => Box::new(effects::sparkle_column::SparkleColumnEffect::new(
            anchor.point(),
            effects::sparkle_column::WHITELIGHT,
        )),
        EffectId::Green993 => Box::new(effects::sparkle_column::SparkleColumnEffect::new(
            anchor.point(),
            effects::sparkle_column::GREEN99,
        )),
        EffectId::Green995 => Box::new(effects::casting_ring::CastingRingEffect::new(
            anchor.point(),
            effects::casting_ring::GREEN995,
        )),
        EffectId::Green996 => Box::new(effects::floor_aura::FloorAuraEffect::new(
            anchor.point(),
            effects::floor_aura::LV99_GREEN,
        )),
        EffectId::MapGhost => Box::new(effects::sparkle_column::SparkleColumnEffect::new(
            anchor.point(),
            effects::sparkle_column::GHOST,
        )),

        EffectId::BeginSpell => Box::new(
            effects::begin_spell::BeginSpellEffect::new(anchor.point()).with_life_ms(duration_ms),
        ),
        EffectId::CoupleCasting | EffectId::HomunCasting => Box::new(
            effects::couple_casting::CoupleCastingEffect::new(anchor.point()),
        ),
        EffectId::AuraBlade => Box::new(effects::aura_blade::AuraBladeEffect::new(anchor.point())),
        EffectId::BlackDevil => {
            Box::new(effects::black_devil::BlackDevilEffect::new(anchor.point()))
        }
        EffectId::BlueCasting => Box::new(
            effects::color_casting::ColorCastingEffect::new(
                anchor.point(),
                effects::color_casting::BLUE,
            )
            .with_life_ms(duration_ms),
        ),
        EffectId::DarkCasting => Box::new(
            effects::color_casting::ColorCastingEffect::new(
                anchor.point(),
                effects::color_casting::DARK,
            )
            .with_life_ms(duration_ms),
        ),
        EffectId::BeginSpell2 => Box::new(
            effects::cast_circle::CastCircleEffect::new(
                anchor.point(),
                effects::cast_circle::BEGINSPELL2,
            )
            .with_life_ms(duration_ms),
        ),
        EffectId::BeginSpell3 => Box::new(
            effects::cast_circle::CastCircleEffect::new(
                anchor.point(),
                effects::cast_circle::BEGINSPELL3,
            )
            .with_life_ms(duration_ms),
        ),
        EffectId::BeginSpell4 => Box::new(
            effects::cast_circle::CastCircleEffect::new(
                anchor.point(),
                effects::cast_circle::BEGINSPELL4,
            )
            .with_life_ms(duration_ms),
        ),
        EffectId::BeginSpell5 => Box::new(
            effects::cast_circle::CastCircleEffect::new(
                anchor.point(),
                effects::cast_circle::BEGINSPELL5,
            )
            .with_life_ms(duration_ms),
        ),
        EffectId::BeginSpell6 => Box::new(
            effects::begin_spell_6::BeginSpell6Effect::new(anchor.point())
                .with_life_ms(duration_ms),
        ),
        EffectId::BeginSpell7 => Box::new(
            effects::cast_circle::CastCircleEffect::new(
                anchor.point(),
                effects::cast_circle::BEGINSPELL7,
            )
            .with_life_ms(duration_ms),
        ),
        EffectId::BeginSpell8 => Box::new(
            effects::cast_circle::CastCircleEffect::new(
                anchor.point(),
                effects::cast_circle::BEGINSPELL8,
            )
            .with_life_ms(duration_ms),
        ),
        EffectId::BeginSpellRed => Box::new(
            effects::color_casting::ColorCastingEffect::new(
                anchor.point(),
                effects::color_casting::SPELL_RED,
            )
            .with_life_ms(duration_ms),
        ),
        EffectId::BeginSpellWhite => Box::new(
            effects::color_casting::ColorCastingEffect::new(
                anchor.point(),
                effects::color_casting::SPELL_WHITE,
            )
            .with_life_ms(duration_ms),
        ),
        EffectId::BeginSpellN => Box::new(
            effects::beginspell_n::BeginspellNEffect::new(anchor.point()).with_life_ms(duration_ms),
        ),

        EffectId::ChangeFire => Box::new(effects::cast_circle::CastCircleEffect::new(
            anchor.point(),
            effects::cast_circle::CHANGE_FIRE,
        )),
        EffectId::ChangeCold => Box::new(effects::cast_circle::CastCircleEffect::new(
            anchor.point(),
            effects::cast_circle::CHANGE_COLD,
        )),
        EffectId::ChangeDark => Box::new(effects::cast_circle::CastCircleEffect::new(
            anchor.point(),
            effects::cast_circle::CHANGE_DARK,
        )),
        EffectId::ChangeWind => Box::new(effects::cast_circle::CastCircleEffect::new(
            anchor.point(),
            effects::cast_circle::CHANGE_WIND,
        )),
        EffectId::ChangeFlame => Box::new(effects::cast_circle::CastCircleEffect::new(
            anchor.point(),
            effects::cast_circle::CHANGE_FLAME,
        )),
        EffectId::ChangeEarth => Box::new(effects::cast_circle::CastCircleEffect::new(
            anchor.point(),
            effects::cast_circle::CHANGE_EARTH,
        )),
        EffectId::Chaingeholy => Box::new(effects::cast_circle::CastCircleEffect::new(
            anchor.point(),
            effects::cast_circle::CHANGE_HOLY,
        )),
        EffectId::ChangePoison => Box::new(effects::cast_circle::CastCircleEffect::new(
            anchor.point(),
            effects::cast_circle::CHANGE_POISON,
        )),

        EffectId::SightRasher => {
            Box::new(effects::sightrasher::SightrasherEffect::new(anchor.point()))
        }
        EffectId::FireSplashHit => Box::new(effects::firesplashhit::FireSplashHitEffect::new(
            anchor.point(),
        )),
        EffectId::ColdHit => Box::new(effects::coldhit::ColdHitEffect::new(anchor.point())),
        EffectId::VenomDust2 => {
            Box::new(effects::venomdust2::VenomDust2Effect::new(anchor.point()))
        }

        EffectId::BeginAsura => {
            Box::new(effects::begin_asura::BeginAsuraEffect::base(anchor.point()))
        }
        EffectId::BeginAsura1 => Box::new(effects::begin_asura::BeginAsuraEffect::elemental(
            anchor.point(),
            0,
        )),
        EffectId::BeginAsura2 => Box::new(effects::begin_asura::BeginAsuraEffect::elemental(
            anchor.point(),
            1,
        )),
        EffectId::BeginAsura3 => Box::new(effects::begin_asura::BeginAsuraEffect::elemental(
            anchor.point(),
            2,
        )),
        EffectId::BeginAsura4 => Box::new(effects::begin_asura::BeginAsuraEffect::elemental(
            anchor.point(),
            3,
        )),
        EffectId::BeginAsura5 => Box::new(effects::begin_asura::BeginAsuraEffect::elemental(
            anchor.point(),
            4,
        )),
        EffectId::BeginAsura6 => Box::new(effects::begin_asura::BeginAsuraEffect::elemental(
            anchor.point(),
            5,
        )),
        EffectId::BeginAsura7 => Box::new(effects::begin_asura::BeginAsuraEffect::elemental(
            anchor.point(),
            6,
        )),
        EffectId::BeginAsura11 => Box::new(effects::begin_asura::BeginAsuraEffect::champion(
            anchor.point(),
        )),

        EffectId::SoulLink => Box::new(effects::soullink::SoullinkEffect::new(anchor.point())),
        EffectId::GrandCross => Box::new(effects::grandcross::GrandcrossEffect::new(
            anchor.point(),
            effects::grandcross::GRANDCROSS,
        )),
        EffectId::GrandCross2 => Box::new(effects::grandcross::GrandcrossEffect::new(
            anchor.point(),
            effects::grandcross::GRANDCROSS2,
        )),

        EffectId::SaintWing => Box::new(effects::saintwing::SaintwingEffect::new(anchor.point())),
        EffectId::Chookgi => Box::new(effects::chookgi::ChookgiEffect::new(
            anchor.point(),
            effects::chookgi::CHOOKGI,
            hit_count.map_or(effects::chookgi::MAX_ORBS, |c| c as usize),
        )),
        EffectId::Chookgi2 => Box::new(effects::chookgi::ChookgiEffect::new(
            anchor.point(),
            effects::chookgi::CHOOKGI2,
            hit_count.map_or(effects::chookgi::MAX_ORBS, |c| c as usize),
        )),
        EffectId::Chookgi3 => Box::new(effects::chookgi::ChookgiEffect::new(
            anchor.point(),
            effects::chookgi::CHOOKGI3,
            hit_count.map_or(effects::chookgi::MAX_ORBS, |c| c as usize),
        )),

        EffectId::Sakura => Box::new(effects::sakura::SakuraEffect::new(
            anchor.point(),
            effects::sakura::SAKURA,
        )),
        EffectId::Maple => Box::new(effects::sakura::SakuraEffect::new(
            anchor.point(),
            effects::sakura::MAPLE,
        )),
        EffectId::Pokjuk => Box::new(effects::pokjuk::PokjukEffect::new(anchor.point())),
        EffectId::PokjukSound => Box::new(effects::pokjuk::PokjukSoundEffect::new()),
        EffectId::FirstAid => Box::new(effects::firstaid::FirstaidEffect::new(anchor.point())),
        EffectId::TorchRed => Box::new(
            effects::animated_texture_billboard::AnimatedTextureBillboardEffect::new(
                anchor.point(),
                effects::animated_texture_billboard::TORCH_RED,
            ),
        ),
        EffectId::TorchGreen => Box::new(
            effects::animated_texture_billboard::AnimatedTextureBillboardEffect::new(
                anchor.point(),
                effects::animated_texture_billboard::TORCH_GREEN,
            ),
        ),
        EffectId::TorchPurple => Box::new(
            effects::animated_texture_billboard::AnimatedTextureBillboardEffect::new(
                anchor.point(),
                effects::animated_texture_billboard::TORCH_PURPLE,
            ),
        ),
        EffectId::Dust => Box::new(
            effects::animated_texture_billboard::AnimatedTextureBillboardEffect::new(
                anchor.point(),
                effects::animated_texture_billboard::DUST,
            ),
        ),

        EffectId::Glow1 => Box::new(
            effects::animated_texture_billboard::AnimatedTextureBillboardEffect::new(
                anchor.point(),
                effects::animated_texture_billboard::GLOW_01,
            ),
        ),
        EffectId::Glow2 => Box::new(
            effects::animated_texture_billboard::AnimatedTextureBillboardEffect::new(
                anchor.point(),
                effects::animated_texture_billboard::GLOW_02,
            ),
        ),
        EffectId::Glow11 => Box::new(
            effects::animated_texture_billboard::AnimatedTextureBillboardEffect::new(
                anchor.point(),
                effects::animated_texture_billboard::GLOW_11,
            ),
        ),
        EffectId::Glow12 => Box::new(
            effects::animated_texture_billboard::AnimatedTextureBillboardEffect::new(
                anchor.point(),
                effects::animated_texture_billboard::GLOW_12,
            ),
        ),

        EffectId::BottomGospel => Box::new(effects::bottom_song::BottomSongEffect::new(
            anchor.point(),
            effects::bottom_song::GOSPEL,
        )),
        EffectId::BottomEvilLand => Box::new(effects::bottom_song::BottomSongEffect::new(
            anchor.point(),
            effects::bottom_song::EVILLAND,
        )),
        EffectId::BottomFortuneKiss => Box::new(effects::bottom_song::BottomSongEffect::new(
            anchor.point(),
            effects::bottom_song::FORTUNEKISS,
        )),
        EffectId::BottomLullaby => Box::new(effects::bottom_song::BottomSongEffect::new(
            anchor.point(),
            effects::bottom_song::LULLABY,
        )),
        EffectId::BottomRichManKim => Box::new(effects::bottom_song::BottomSongEffect::new(
            anchor.point(),
            effects::bottom_song::RICHMANKIM,
        )),
        EffectId::BottomDrumBattlefield => Box::new(effects::bottom_song::BottomSongEffect::new(
            anchor.point(),
            effects::bottom_song::DRUMBATTLEFIELD,
        )),
        EffectId::BottomRingnibelungen => Box::new(effects::bottom_song::BottomSongEffect::new(
            anchor.point(),
            effects::bottom_song::RINGNIBELUNGEN,
        )),
        EffectId::BottomIntoAbyss => Box::new(effects::bottom_song::BottomSongEffect::new(
            anchor.point(),
            effects::bottom_song::INTOABYSS,
        )),
        EffectId::BottomWhistle => Box::new(effects::bottom_song::BottomSongEffect::new(
            anchor.point(),
            effects::bottom_song::WHISTLE,
        )),
        EffectId::BottomPoemBragi => Box::new(effects::bottom_song::BottomSongEffect::new(
            anchor.point(),
            effects::bottom_song::POEMBRAGI,
        )),
        EffectId::BottomAppleIdun => Box::new(effects::bottom_song::BottomSongEffect::new(
            anchor.point(),
            effects::bottom_song::APPLEIDUN,
        )),
        EffectId::BottomHumming => Box::new(effects::bottom_song::BottomSongEffect::new(
            anchor.point(),
            effects::bottom_song::HUMMING,
        )),

        EffectId::BottomVo => Box::new(effects::bottom_volcano::BottomVolcanoEffect::new(
            anchor.point(),
            effects::bottom_volcano::VOLCANO_RED,
        )),
        EffectId::BottomDe => Box::new(effects::bottom_volcano::BottomVolcanoEffect::new(
            anchor.point(),
            effects::bottom_volcano::VOLCANO_BLUE,
        )),
        EffectId::BottomVi => Box::new(effects::bottom_volcano::BottomVolcanoEffect::new(
            anchor.point(),
            effects::bottom_volcano::VOLCANO_GREEN,
        )),
        EffectId::BottomSuiton => Box::new(effects::bottom_volcano::BottomVolcanoEffect::new(
            anchor.point(),
            effects::bottom_volcano::SUITON,
        )),

        EffectId::BottomBasilica => {
            Box::new(effects::basilica::BasilicaEffect::new(anchor.point()))
        }

        EffectId::BottomMag => Box::new(effects::bottom_magnus::BottomMagnusEffect::new(
            anchor.point(),
            effects::bottom_magnus::MAGNUS,
        )),
        EffectId::BottomFogWall => Box::new(effects::bottom_magnus::BottomMagnusEffect::new(
            anchor.point(),
            effects::bottom_magnus::FOGWALL,
        )),

        EffectId::BottomHermode => Box::new(effects::bottom_hermode::BottomHermodeEffect::new(
            anchor.point(),
            effects::bottom_hermode::HERMODE,
        )),
        EffectId::BottomRokisweil => Box::new(effects::bottom_out::BottomOutEffect::new(
            anchor.point(),
            effects::bottom_out::ROKISWEIL,
        )),

        EffectId::BottomLa => Box::new(
            effects::bottom_landprotector::BottomLandProtectorEffect::new(
                anchor.point(),
                effects::bottom_landprotector::LA,
            ),
        ),
        EffectId::BottomRunner => Box::new(
            effects::bottom_landprotector::BottomLandProtectorEffect::new(
                anchor.point(),
                effects::bottom_landprotector::RUNNER,
            ),
        ),
        EffectId::BottomTransfer => Box::new(
            effects::bottom_landprotector::BottomLandProtectorEffect::new(
                anchor.point(),
                effects::bottom_landprotector::TRANSFER,
            ),
        ),
        EffectId::BottomSpider => Box::new(
            effects::bottom_landprotector::BottomLandProtectorEffect::new(
                anchor.point(),
                effects::bottom_landprotector::SPIDER,
            ),
        ),

        EffectId::BottomEternalChaos => Box::new(effects::bottom_light::BottomLightEffect::new(
            anchor.point(),
            effects::bottom_light::ETERNALCHAOS,
        )),
        EffectId::BottomSiegfried => Box::new(effects::bottom_light::BottomLightEffect::new(
            anchor.point(),
            effects::bottom_light::SIEGFRIED,
        )),

        EffectId::BottomDissonance => {
            Box::new(effects::bottom_vertical::BottomVerticalEffect::new(
                anchor.point(),
                effects::bottom_vertical::DISSONANCE,
            ))
        }
        EffectId::BottomUglyDance => Box::new(effects::bottom_vertical::BottomVerticalEffect::new(
            anchor.point(),
            effects::bottom_vertical::UGLYDANCE,
        )),
        EffectId::BottomAssassinCross => {
            Box::new(effects::bottom_vertical::BottomVerticalEffect::new(
                anchor.point(),
                effects::bottom_vertical::ASSASSINCROSS,
            ))
        }
        EffectId::BottomDontForgetMe => {
            Box::new(effects::bottom_vertical::BottomVerticalEffect::new(
                anchor.point(),
                effects::bottom_vertical::DONTFORGETME,
            ))
        }
        EffectId::BottomServiceForYou => {
            Box::new(effects::bottom_vertical::BottomVerticalEffect::new(
                anchor.point(),
                effects::bottom_vertical::SERVICEFORYOU,
            ))
        }

        EffectId::PotionPillar => Box::new(effects::potion_pillar::PotionPillarEffect::new(
            anchor.point(),
            effects::potion_pillar::DEFAULT,
        )),
        EffectId::Revive => Box::new(effects::revive::ReviveEffect::new(anchor.point())),
        EffectId::Pierce => {
            let (from, to) = anchor.trail();
            Box::new(effects::pierce::PierceEffect::new_with_level(
                from,
                to,
                hit_count.unwrap_or(1),
            ))
        }
        EffectId::PotionBerserk => Box::new(effects::potion_berserk::PotionBerserkEffect::new(
            anchor.point(),
        )),
        EffectId::PotionCon => Box::new(effects::potion_con::PotionConEffect::new(
            anchor.point(),
            str_aliases(EffectId::PotionCon)[0],
            effects::potion_con::CONCENTRATION,
        )),
        EffectId::Potion => Box::new(effects::potion_con::PotionConEffect::new(
            anchor.point(),
            str_aliases(EffectId::Potion)[0],
            effects::potion_con::AWAKENING,
        )),

        EffectId::BowlingBash => {
            let (from, to) = anchor.trail();
            Box::new(effects::bowling_bash::BowlingBashEffect::new_with_direction(from, to))
        }
        EffectId::DragonSmoke => {
            let (from, to) = anchor.trail();
            Box::new(effects::dragonsmoke::DragonsmokeEffect::new(from, to))
        }

        EffectId::SummonSlave => Box::new(effects::summon_slave::SummonSlaveEffect::new(
            anchor.point(),
        )),
        EffectId::BubbleDrop => {
            Box::new(effects::bubble_drop::BubbleDropEffect::new(anchor.point()))
        }
        EffectId::Cartter => Box::new(effects::cartter::CartterEffect::new(anchor.point())),
        EffectId::IceArrow => Box::new(effects::magic_bolt::MagicBoltEffect::new(
            anchor.point(),
            hit_count.unwrap_or(1),
            effects::magic_bolt::ICE_ARROW,
        )),

        EffectId::SonicBlow | EffectId::OverThrust => {
            Box::new(effects::overthrust::OverthrustEffect::new(anchor.point()))
        }
        EffectId::CallZone => Box::new(effects::callzone::CallzoneEffect::new(anchor.point())),
        EffectId::GroundSample => Box::new(effects::ground_sample::GroundSampleEffect::new(
            anchor.point(),
        )),

        other if is_hybrid(other) => Box::new(effects::placeholder::HybridPlaceholderEffect::new(
            anchor.point(),
            str_aliases(other)[0],
        )),
        _ => Box::new(effects::placeholder::PlaceholderEffect::new(anchor.point())),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has_real_impl(id: EffectId) -> bool {
        make_effect(id, EffectAnchor::Point([0.0; 3]), None, None, None)
            .is_some_and(|e| !e.is_placeholder())
    }

    #[test]
    fn warp_dispatches() {
        let e = make_effect(
            EffectId::Warp,
            EffectAnchor::Point([0.0; 3]),
            None,
            None,
            None,
        );
        assert!(e.is_some());
        assert!(has_real_impl(EffectId::Warp));
    }

    #[test]
    fn damage_numbers_dispatch_as_custom_and_emit_request() {
        use crate::effect_trait::EffectUpdateCtx;
        use crate::table::effect_spec;

        for (id, expected) in [
            (EffectId::Damage1, [1.0, 0.0, 0.0]),
            (EffectId::Damage12, [1.0, 0.0, 0.0]),
            (EffectId::Damage13, [1.0, 100.0 / 255.0, 1.0]),
            (EffectId::GreenNumber, [0.0, 1.0, 0.0]),
            (EffectId::BlueNumber, [64.0 / 255.0, 124.0 / 255.0, 1.0]),
            (EffectId::RedNumber, [1.0, 0.0, 0.0]),
            (EffectId::PurpleNumber, [1.0, 50.0 / 255.0, 1.0]),
            (EffectId::BlackNumber, [0.0, 0.0, 0.0]),
            (EffectId::WhiteNumber, [1.0, 1.0, 1.0]),
            (EffectId::YellowNumber, [1.0, 1.0, 0.0]),
            (EffectId::PinkNumber, [1.0, 85.0 / 255.0, 177.0 / 255.0]),
        ] {
            assert!(
                matches!(effect_spec(id), Some(crate::spec::EffectSpec::Custom)),
                "{id:?} must resolve to Custom, not a shadowing str alias",
            );
            let mut e = make_effect(id, EffectAnchor::Point([0.0; 3]), None, None, None)
                .expect("damage-number effect must dispatch");
            e.update(&EffectUpdateCtx {
                delta: 1.0 / 60.0,
                camera_target: None,
                caster_yaw: None,
            });
            let req = e.take_number_request().expect("emits a number request");
            assert_eq!(req.value, 1);
            assert_eq!(req.color, expected);
        }
    }

    #[test]
    fn effect_anchor_propagates_to_first_draw_call() {
        use crate::draw::{EffectDrawList, EffectPrimitiveDraw};
        use crate::effect_trait::{EffectRenderCtx, EffectUpdateCtx};

        let anchor_pos = [10.0, 0.0, 20.0];
        let mut effect = make_effect(
            EffectId::MagnumBreak,
            EffectAnchor::Point(anchor_pos),
            None,
            None,
            None,
        )
        .expect("magnum break must dispatch");
        effect.update(&EffectUpdateCtx {
            delta: 1.0 / 60.0,
            camera_target: None,
            caster_yaw: None,
        });
        let mut draws = EffectDrawList::new();
        effect.collect_draws(
            &mut draws,
            &EffectRenderCtx {
                camera: Default::default(),
                screen_w: 800.0,
                screen_h: 600.0,
                elapsed: 0.0,
            },
        );
        let pos = draws
            .primitives
            .iter()
            .find_map(|p| match p {
                EffectPrimitiveDraw::BillboardRing { pos, .. } => Some(*pos),
                _ => None,
            })
            .expect("magnum_break emits a BillboardRing");
        assert!(
            (pos[0] - anchor_pos[0]).abs() < 1e-3 && (pos[2] - anchor_pos[2]).abs() < 1e-3,
            "BillboardRing pos {pos:?} should match anchor {anchor_pos:?}",
        );
    }

    #[test]
    fn effect_anchor_point_helper_collapses_both_variants() {
        assert_eq!(
            EffectAnchor::Point([1.0, 2.0, 3.0]).point(),
            [1.0, 2.0, 3.0]
        );
        assert_eq!(
            EffectAnchor::Trail {
                from: [7.0, 0.0, 8.0],
                to: [50.0, 0.0, 60.0],
            }
            .point(),
            [7.0, 0.0, 8.0],
        );
    }

    #[test]
    fn unimplemented_custom_falls_back_to_placeholder() {
        assert!(
            make_effect(
                EffectId::Steal,
                EffectAnchor::Point([0.0; 3]),
                None,
                None,
                None
            )
            .is_some()
        );
        assert!(!has_real_impl(EffectId::Steal));
    }

    #[test]
    fn torch_recolours_dispatch_to_animated_texture_billboard() {
        for id in [
            EffectId::TorchRed,
            EffectId::TorchGreen,
            EffectId::TorchPurple,
            EffectId::Dust,
            EffectId::Glow1,
            EffectId::Glow2,
            EffectId::Glow11,
            EffectId::Glow12,
        ] {
            assert!(has_real_impl(id), "{:?} must have a real factory impl", id);
            let e = make_effect(id, EffectAnchor::Point([0.0; 3]), None, None, None).unwrap();
            assert_eq!(
                e.str_overlay(),
                None,
                "{:?} is pure custom, no STR overlay",
                id
            );
        }
    }

    #[test]
    fn bottom_vertical_variants_dispatch_to_world_quad_strips() {
        for id in [
            EffectId::BottomDissonance,
            EffectId::BottomUglyDance,
            EffectId::BottomAssassinCross,
            EffectId::BottomDontForgetMe,
            EffectId::BottomServiceForYou,
        ] {
            assert!(has_real_impl(id), "{:?} must have a real impl", id);
            let e = make_effect(id, EffectAnchor::Point([0.0; 3]), None, None, None).unwrap();
            assert_eq!(e.str_overlay(), None);
        }
    }

    #[test]
    fn bottom_hermode_dispatches_to_world_quad_cube() {
        assert!(has_real_impl(EffectId::BottomHermode));
        let e = make_effect(
            EffectId::BottomHermode,
            EffectAnchor::Point([0.0; 3]),
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(e.str_overlay(), None);
    }

    #[test]
    fn bottom_rokisweil_dispatches_to_billboard_pulse() {
        assert!(has_real_impl(EffectId::BottomRokisweil));
        let e = make_effect(
            EffectId::BottomRokisweil,
            EffectAnchor::Point([0.0; 3]),
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(e.str_overlay(), None);
    }

    #[test]
    fn bottom_landprotector_variants_dispatch_to_world_quad_square() {
        for id in [
            EffectId::BottomLa,
            EffectId::BottomRunner,
            EffectId::BottomTransfer,
            EffectId::BottomSpider,
        ] {
            assert!(has_real_impl(id), "{:?} must have a real impl", id);
            let e = make_effect(id, EffectAnchor::Point([0.0; 3]), None, None, None).unwrap();
            assert_eq!(e.str_overlay(), None);
        }
    }

    #[test]
    fn bottom_light_variants_dispatch_to_world_quad_curtain() {
        for id in [EffectId::BottomEternalChaos, EffectId::BottomSiegfried] {
            assert!(has_real_impl(id), "{:?} must have a real impl", id);
            let e = make_effect(id, EffectAnchor::Point([0.0; 3]), None, None, None).unwrap();
            assert_eq!(e.str_overlay(), None);
        }
    }

    #[test]
    fn bottom_magnus_variants_dispatch_to_frustum_pillar() {
        for id in [EffectId::BottomMag, EffectId::BottomFogWall] {
            assert!(has_real_impl(id), "{:?} must have a real impl", id);
            let e = make_effect(id, EffectAnchor::Point([0.0; 3]), None, None, None).unwrap();
            assert_eq!(e.str_overlay(), None);
        }
    }

    #[test]
    fn bottom_songs_dispatch_to_real_impl() {
        for id in [
            EffectId::BottomGospel,
            EffectId::BottomEvilLand,
            EffectId::BottomFortuneKiss,
            EffectId::BottomLullaby,
            EffectId::BottomRichManKim,
            EffectId::BottomDrumBattlefield,
            EffectId::BottomRingnibelungen,
            EffectId::BottomIntoAbyss,
            EffectId::BottomWhistle,
            EffectId::BottomPoemBragi,
            EffectId::BottomAppleIdun,
            EffectId::BottomHumming,
        ] {
            assert!(has_real_impl(id), "{:?} must have a real factory impl", id);
            let e = make_effect(id, EffectAnchor::Point([0.0; 3]), None, None, None).unwrap();
            assert_eq!(
                e.str_overlay(),
                None,
                "{:?} is pure custom, no STR overlay",
                id
            );
        }
    }

    #[test]
    fn bottom_volcano_and_basilica_dispatch_to_real_impl() {
        use super::super::spec::{EffectAnchor, EffectSpec};
        use super::super::table::effect_spec;
        for id in [
            EffectId::BottomVo,
            EffectId::BottomDe,
            EffectId::BottomVi,
            EffectId::BottomSuiton,
            EffectId::BottomBasilica,
        ] {
            assert!(has_real_impl(id), "{:?} must have a real factory impl", id);
            let e = make_effect(id, EffectAnchor::Point([0.0; 3]), None, None, None).unwrap();
            assert_eq!(
                e.str_overlay(),
                None,
                "{:?} is pure custom, no STR overlay",
                id
            );
            assert!(
                matches!(effect_spec(id), Some(EffectSpec::Custom)),
                "{:?} spec must be Custom, got {:?}",
                id,
                effect_spec(id),
            );
        }
    }

    #[test]
    fn tarot_and_slowcast_dispatch_to_custom_billboards() {
        use super::super::spec::{EffectAnchor, EffectSpec};
        use super::super::table::effect_spec;
        for id in [
            EffectId::TarotCard1,
            EffectId::TarotCard14,
            EffectId::NpcSlowCast,
        ] {
            assert!(has_real_impl(id), "{:?} must have a real factory impl", id);
            let e = make_effect(id, EffectAnchor::Point([0.0; 3]), None, None, None).unwrap();
            assert_eq!(e.str_overlay(), None, "{:?} has no STR overlay", id);
            assert!(
                matches!(effect_spec(id), Some(EffectSpec::Custom)),
                "{:?} spec must be Custom, got {:?}",
                id,
                effect_spec(id),
            );
        }
    }

    #[test]
    fn mappillar_family_dispatches_to_custom_without_str() {
        use super::super::spec::{EffectAnchor, EffectSpec};
        use super::super::table::effect_spec;
        for id in [
            EffectId::MapPillar,
            EffectId::MapPillar2,
            EffectId::MapPillar3,
            EffectId::MapPillar4,
        ] {
            assert!(has_real_impl(id), "{:?} must have a real factory impl", id);
            let e = make_effect(id, EffectAnchor::Point([0.0; 3]), None, None, None).unwrap();
            assert_eq!(e.str_overlay(), None, "{:?} has no STR overlay", id);
            assert!(
                matches!(effect_spec(id), Some(EffectSpec::Custom)),
                "{:?} spec must be Custom, got {:?}",
                id,
                effect_spec(id),
            );
        }
    }

    #[test]
    fn batch_fh_dispatches_to_real_impls() {
        use super::super::spec::EffectAnchor;
        for id in [
            EffectId::SonicBlowHit,
            EffectId::CartRevolution,
            EffectId::GumGang2,
            EffectId::Napalmvalcan,
        ] {
            assert!(has_real_impl(id), "{:?} must have a real factory impl", id);
            let _ = make_effect(id, EffectAnchor::Point([0.0; 3]), None, None, None).unwrap();
        }
        let cart = make_effect(
            EffectId::CartRevolution,
            EffectAnchor::Point([0.0; 3]),
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(cart.str_overlay(), Some("CartRevolution"));
        use super::super::spec::EffectSpec;
        use super::super::table::effect_spec;
        assert!(matches!(
            effect_spec(EffectId::HamiCastle),
            Some(EffectSpec::Spr { .. })
        ));
    }

    #[test]
    fn hybrid_placeholder_carries_str_overlay() {
        let e = make_effect(
            EffectId::Coin,
            EffectAnchor::Point([0.0; 3]),
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(e.str_overlay(), Some(str_aliases(EffectId::Coin)[0]));
    }

    #[test]
    fn soulstrike_dispatches_with_trail_and_hit_count() {
        assert!(has_real_impl(EffectId::SoulStrike));
        let e = make_effect(
            EffectId::SoulStrike,
            EffectAnchor::Trail {
                from: [0.0, 0.0, 0.0],
                to: [0.0, 0.0, 60.0],
            },
            Some(3),
            None,
            None,
        )
        .unwrap();
        assert_eq!(e.str_overlay(), None);
    }

    #[test]
    fn tanji_family_dispatches_as_custom_trail_not_str() {
        use super::super::spec::EffectSpec;
        use super::super::table::effect_spec;
        for id in [
            EffectId::Tanji,
            EffectId::Tanji2,
            EffectId::AlAttack1,
            EffectId::AlAttack2,
            EffectId::AlAttack3,
            EffectId::AlAttack4,
            EffectId::ShieldBoomerang,
            EffectId::ShieldBoomerang2,
            EffectId::ShieldBoomerang3,
            EffectId::Slim,
            EffectId::Slim2,
            EffectId::Slim3,
        ] {
            assert!(has_real_impl(id), "{id:?} must have a real impl");
            assert!(
                matches!(effect_spec(id), Some(EffectSpec::Custom)),
                "{id:?} spec"
            );
            let e = make_effect(
                id,
                EffectAnchor::Trail {
                    from: [0.0, 0.0, 0.0],
                    to: [0.0, 0.0, 40.0],
                },
                Some(1),
                None,
                None,
            )
            .unwrap();
            assert_eq!(e.str_overlay(), None);
        }
    }
}
