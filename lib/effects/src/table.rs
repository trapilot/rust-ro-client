use models::enums::effect_id::EffectId;

use super::buckets::{is_custom_bucket, is_noop_bucket};
use super::effect_trait::CameraShake;
use super::effects::{
    aciddemon, agiup, attack_energy, aura_blade, banjjakii, barrier, bash, bash3d, begin_asura,
    begin_spell, begin_spell_6, big_portal, blessing, blitzbeat, body_buff, body_tint, bottom_box,
    bottom_sanctuary_pillar, bowling_bash, bubble_drop, callzone, cartrevolution, cartter,
    cast_circle, chemical, chookgi, cloud_projectile, color_casting, colorpaper, cone,
    couple_casting, curseattack, defender, detecting, dome_ring, dragonsmoke, endure, energy_drain,
    enhance, entry, exit as exit_effect, fireball, fireivy, firepillaron, firstaid, flasher,
    flowercast, frost_diver, fullscreen_overlay, glasswall, glasswall2, grandcross, grimtooth,
    grimtooth_atk, ground_sample, guard, gumgang, gumgang2, hasteup, heal, healsp, heartcasting,
    heavensdrive, hit, hit2, hit5_6, hitdark, kouenka, light_sphere, linelink, m_ef02, magic_bolt,
    magnum_break, mapzone, multibody, napalmbeat, napalmvalcan, orbit_burst, overthrust,
    particle_up, peong, peong_up, pierce, pokjuk, portal, portal_wind, portal2, potion_berserk,
    potion_con, potion_pillar, pressure, providence, quakebody, rainbow, ready_portal, revive,
    rg_coin, saintwing, sakura, sandwind, sight, slash, sma, sonicblowhit, soul_breaker,
    soul_strike, soullink, spearbmr, spherewind, spraypond, squarebody, status_up, stin,
    storm_kick, stormgust, summon_slave, super_angel, teihit, teleportation, texture_falling,
    throw_item, thunderstorm2, tripleattack, turnundead, twilight, volcano, warp, waterball,
    waterball2, wind, yufitel_hit, yupitel,
};
use super::spec::{EffectSpec, SprBodyRecolor};
use super::spr_aliases::spr_def;
use super::spr_burst::spr_burst_params;
use super::str_aliases::str_aliases;

pub fn effect_spec(id: EffectId) -> Option<EffectSpec> {
    Some(match id {
        EffectId::Warp => EffectSpec::Custom,

        EffectId::Damage1 | EffectId::Damage12 | EffectId::Damage13 => EffectSpec::Custom,

        EffectId::MagnumBreak => EffectSpec::Custom,
        EffectId::Magnum2 => EffectSpec::Custom,
        EffectId::GiExplosion => EffectSpec::Custom,

        EffectId::ThunderStorm2 => EffectSpec::Custom,

        EffectId::M02 => EffectSpec::Custom,

        EffectId::Kaizel => EffectSpec::Custom,

        EffectId::StopEffect => EffectSpec::Custom,

        EffectId::Angel2 | EffectId::Angel3 => EffectSpec::Custom,

        EffectId::Guard | EffectId::Guard2 | EffectId::Guard3 => EffectSpec::Custom,

        EffectId::StormKick
        | EffectId::StormKick1
        | EffectId::StormKick2
        | EffectId::StormKick3
        | EffectId::StormKick6
        | EffectId::StormKick7 => EffectSpec::Custom,

        EffectId::Peong => EffectSpec::Custom,

        EffectId::StormKick4 | EffectId::StormKick5 => EffectSpec::Custom,

        EffectId::ChemicalProtection => EffectSpec::Custom,
        EffectId::MgAttack2 => EffectSpec::Custom,
        EffectId::Chemical2 => EffectSpec::Custom,
        EffectId::Chemical2Dash => EffectSpec::Custom,
        EffectId::Chemical3 => EffectSpec::Custom,
        EffectId::Chemical4 => EffectSpec::Custom,
        EffectId::Smatk1 => EffectSpec::Custom,
        EffectId::Smatk2 => EffectSpec::Custom,
        EffectId::Smatk3 => EffectSpec::Custom,
        EffectId::Smatk4 => EffectSpec::Custom,

        EffectId::Stin => EffectSpec::Custom,
        EffectId::SoulBreaker | EffectId::SoulBreaker2 => EffectSpec::Custom,
        EffectId::TeiHit2 | EffectId::BackStap => EffectSpec::Custom,

        EffectId::TripleAttack => EffectSpec::Custom,
        EffectId::TripleAttack2 => EffectSpec::Custom,
        EffectId::TripleAttack3 => EffectSpec::Custom,

        EffectId::SphereWind => EffectSpec::Custom,
        EffectId::SphereWind2 => EffectSpec::Custom,
        EffectId::SphereWind3 => EffectSpec::Custom,
        EffectId::Baby => EffectSpec::Custom,
        EffectId::Stin2 => EffectSpec::Custom,
        EffectId::Stin4 => EffectSpec::Custom,
        EffectId::Stin5 => EffectSpec::Custom,
        EffectId::Stin3 => EffectSpec::Custom,
        EffectId::Sma => EffectSpec::Custom,
        EffectId::Sma2 => EffectSpec::Custom,
        EffectId::Sma3 => EffectSpec::Custom,

        EffectId::ThrowItem
        | EffectId::ThrowItem2
        | EffectId::ThrowItem3
        | EffectId::ThrowItem4
        | EffectId::ThrowItem5
        | EffectId::ThrowItem6
        | EffectId::ThrowItem7
        | EffectId::ThrowItem8
        | EffectId::ThrowItem9
        | EffectId::ThrowItem10 => EffectSpec::Custom,

        EffectId::RgCoin => EffectSpec::Custom,
        EffectId::RgCoin2 => EffectSpec::Custom,
        EffectId::RgCoin3 => EffectSpec::Custom,

        EffectId::Intimidate => EffectSpec::Custom,

        EffectId::SummonSlave => EffectSpec::Custom,
        EffectId::BubbleDrop => EffectSpec::Custom,
        EffectId::Cartter => EffectSpec::Custom,
        EffectId::IceArrow => EffectSpec::Custom,

        EffectId::Tanji
        | EffectId::Tanji2
        | EffectId::AlAttack1
        | EffectId::AlAttack2
        | EffectId::AlAttack3
        | EffectId::AlAttack4
        | EffectId::ShieldBoomerang
        | EffectId::ShieldBoomerang2
        | EffectId::ShieldBoomerang3 => EffectSpec::Custom,

        EffectId::Twilight1 | EffectId::Twilight2 | EffectId::Twilight3 => EffectSpec::Custom,

        EffectId::Slim | EffectId::Slim2 | EffectId::Slim3 | EffectId::Pressure => {
            EffectSpec::Custom
        }

        EffectId::Hit1 => EffectSpec::Custom,
        EffectId::Hit2 => EffectSpec::Custom,
        EffectId::Hit3 => EffectSpec::Custom,
        EffectId::Hit4 => EffectSpec::Custom,
        EffectId::Hit5 => EffectSpec::Custom,
        EffectId::Hit6 => EffectSpec::Custom,

        EffectId::SonicBlowHit => EffectSpec::Custom,
        EffectId::CartRevolution => EffectSpec::Custom,
        EffectId::Napalmvalcan => EffectSpec::Custom,

        EffectId::StormGust => EffectSpec::Custom,

        EffectId::BottomSanc => EffectSpec::Custom,

        EffectId::Bash => EffectSpec::Custom,

        EffectId::HasteUp => EffectSpec::Custom,
        EffectId::Flasher => EffectSpec::Custom,

        EffectId::Blessing => EffectSpec::Custom,

        EffectId::HealSp => EffectSpec::Custom,

        EffectId::Portal => EffectSpec::Custom,

        EffectId::Portal2 | EffectId::Portal3 => EffectSpec::Custom,

        EffectId::Portal4 | EffectId::Portal5 => EffectSpec::Custom,

        EffectId::Mgdef1 | EffectId::Mgdef2 | EffectId::Mgdef3 | EffectId::Mgdef4 => {
            EffectSpec::Custom
        }

        EffectId::HalfSphere => EffectSpec::Custom,
        EffectId::AttackEnergy => EffectSpec::Custom,
        EffectId::AttackEnergy2 => EffectSpec::Custom,

        EffectId::BigPortal => EffectSpec::Custom,
        EffectId::BigPortal2 => EffectSpec::Custom,

        EffectId::ReadyPortal => EffectSpec::Custom,

        EffectId::Teleportation => EffectSpec::Custom,

        EffectId::SprayPond => EffectSpec::Custom,

        EffectId::GlassWall => EffectSpec::Custom,

        EffectId::Endure => EffectSpec::Custom,

        EffectId::Enhance => EffectSpec::Custom,

        EffectId::Entry => EffectSpec::Custom,

        EffectId::Exit => EffectSpec::Custom,

        EffectId::FireArrow => EffectSpec::Custom,
        EffectId::FireBall => EffectSpec::Custom,
        EffectId::SoulStrike => EffectSpec::Custom,
        EffectId::SoulStrike2 => EffectSpec::Custom,
        EffectId::BloodDrain => EffectSpec::Custom,
        EffectId::EnergyDrain => EffectSpec::Custom,
        EffectId::EnergyDrain2 => EffectSpec::Custom,
        EffectId::EnergyDrain3 => EffectSpec::Custom,
        EffectId::Yufitel => EffectSpec::Custom,

        EffectId::BlitzBeat => EffectSpec::Custom,
        EffectId::WaterBall => EffectSpec::Custom,
        EffectId::FireIvy => EffectSpec::Custom,
        EffectId::Detecting => EffectSpec::Custom,
        EffectId::TopRank => EffectSpec::Custom,
        EffectId::Party => EffectSpec::Custom,
        EffectId::CurseAttack => EffectSpec::Custom,

        EffectId::MapMagicZone | EffectId::MapMagicZone2 | EffectId::Glow4 => EffectSpec::Custom,

        EffectId::Waterfall
        | EffectId::Waterfall90
        | EffectId::WaterfallSmall
        | EffectId::WaterfallSmall90
        | EffectId::WaterfallT2
        | EffectId::WaterfallT290
        | EffectId::WaterfallSmallT2
        | EffectId::WaterfallSmallT290
        | EffectId::BlueFall
        | EffectId::BlueFall90
        | EffectId::FastBlueFall
        | EffectId::FastBlueFall90 => EffectSpec::Custom,

        EffectId::Cloud
        | EffectId::Cloud2
        | EffectId::Cloud3
        | EffectId::Cloud4
        | EffectId::Cloud5
        | EffectId::Cloud6
        | EffectId::Cloud7
        | EffectId::Cloud8 => EffectSpec::Custom,
        EffectId::NapalmBeat => EffectSpec::Custom,
        EffectId::SandWind => EffectSpec::Custom,

        EffectId::HeavensDrive => EffectSpec::Custom,
        EffectId::Bottom | EffectId::Bottom2 => EffectSpec::Custom,
        EffectId::Cone => EffectSpec::Custom,
        EffectId::FlowerCast => EffectSpec::Custom,

        EffectId::Yufitelhit | EffectId::Yufitel2 => EffectSpec::Custom,
        EffectId::TextureFalling => EffectSpec::Custom,

        EffectId::TwoHandQuicken | EffectId::SpearQuicken | EffectId::Lkconcentration => {
            EffectSpec::Custom
        }
        EffectId::Bunsinjyutsu => EffectSpec::Custom,

        EffectId::QuakeBody => EffectSpec::Custom,
        EffectId::QuakeBody2 => EffectSpec::Custom,
        EffectId::QuakeBody3 => EffectSpec::Custom,
        EffectId::QuakeBody4 => EffectSpec::Custom,

        EffectId::RedBody => EffectSpec::Custom,
        EffectId::TransBlueBody => EffectSpec::Custom,
        EffectId::PinkBody => EffectSpec::Custom,
        EffectId::LinkLight => EffectSpec::Custom,
        EffectId::MagicCrasher => EffectSpec::Custom,
        EffectId::MagicCrasher2 => EffectSpec::Custom,
        EffectId::HitBody => EffectSpec::Custom,
        EffectId::FalconAssault => EffectSpec::Custom,

        // Tint-flicker family (colour ↔ white per frame) — Custom; aliases removed.
        EffectId::ChemicalBody => EffectSpec::Custom,
        EffectId::PierceBody => EffectSpec::Custom,
        EffectId::Memorize => EffectSpec::Custom,
        EffectId::DoubleCastBody => EffectSpec::Custom,
        EffectId::GreenBody => EffectSpec::Custom,
        EffectId::Shrink => EffectSpec::Custom,
        EffectId::RejectSword => EffectSpec::Custom,

        EffectId::BlueBody => EffectSpec::Custom,
        EffectId::RedLightBody => EffectSpec::Custom,
        EffectId::RedHit => EffectSpec::Custom,
        EffectId::BlueHit => EffectSpec::Custom,

        EffectId::MadnessBlue => EffectSpec::Custom,
        EffectId::MadnessRed => EffectSpec::Custom,

        EffectId::PressedBody => EffectSpec::Custom,
        EffectId::KickedBody => EffectSpec::Custom,

        EffectId::ReflectBody => EffectSpec::Custom,
        EffectId::Assumptio => EffectSpec::Custom,
        EffectId::LightBlade => EffectSpec::Custom,
        EffectId::AuraBlade2 => EffectSpec::Custom,
        EffectId::DaSpace => EffectSpec::Custom,
        EffectId::UndeadBody => EffectSpec::Custom,

        EffectId::AcidDemon => EffectSpec::Custom,
        EffectId::Rainbow => EffectSpec::Custom,
        EffectId::Agiup => EffectSpec::Custom,
        EffectId::LightSphere => EffectSpec::Custom,
        EffectId::LightSphere2 => EffectSpec::Custom,

        EffectId::FrostDiver => EffectSpec::Custom,
        EffectId::FrostDiver2 => EffectSpec::Custom,

        EffectId::Sight => EffectSpec::Custom,
        EffectId::Ruwach => EffectSpec::Custom,
        EffectId::Sight2 => EffectSpec::Custom,

        EffectId::IncAgility | EffectId::DecAgility | EffectId::IncAgiDex => EffectSpec::Custom,

        EffectId::LandProtector => EffectSpec::Custom,
        EffectId::Volcano => EffectSpec::Custom,
        EffectId::Deluge => EffectSpec::Custom,
        EffectId::ViolentGale => EffectSpec::Custom,
        EffectId::Ganbantein => EffectSpec::Custom,
        EffectId::GumGang3 => EffectSpec::Custom,
        EffectId::GumGang2 => EffectSpec::Custom,
        EffectId::GumGang => EffectSpec::Custom,
        EffectId::SteelBody => EffectSpec::Custom,
        EffectId::GumGangNpc => EffectSpec::Custom,
        EffectId::DoubleGumGang => EffectSpec::Custom,
        EffectId::DoubleGumGang2 => EffectSpec::Custom,
        EffectId::DoubleGumGang3 => EffectSpec::Custom,
        EffectId::Defender => EffectSpec::Custom,
        EffectId::ReflectShield => EffectSpec::Custom,

        EffectId::Heal => EffectSpec::Custom,
        EffectId::Heal2 => EffectSpec::Custom,
        EffectId::Heal3 => EffectSpec::Custom,
        EffectId::Heal4 => EffectSpec::Custom,

        EffectId::AbsorbSpirits => EffectSpec::Custom,
        EffectId::Exit2 => EffectSpec::Custom,
        EffectId::Entry2 => EffectSpec::Custom,
        EffectId::Smdef => EffectSpec::Custom,
        EffectId::Teleportation2 => EffectSpec::Custom,
        EffectId::HeartCasting => EffectSpec::Custom,
        EffectId::ColorPaper => EffectSpec::Custom,
        EffectId::ReadyPortal2 => EffectSpec::Custom,
        EffectId::CoupleCasting | EffectId::HomunCasting => EffectSpec::Custom,
        EffectId::Gravitation => EffectSpec::Custom,
        EffectId::WindBuff => EffectSpec::Custom,
        EffectId::Wind => EffectSpec::Custom,
        EffectId::Bash3d
        | EffectId::Bash3d2
        | EffectId::Bash3d3
        | EffectId::Bash3d4
        | EffectId::Bash3d5 => EffectSpec::Custom,
        EffectId::TrueSight => EffectSpec::Custom,

        EffectId::BeginSpell => EffectSpec::Custom,
        EffectId::AuraBlade => EffectSpec::Custom,
        EffectId::BeginSpell8 => EffectSpec::Custom,
        EffectId::BeginSpell2
        | EffectId::BeginSpell3
        | EffectId::BeginSpell4
        | EffectId::BeginSpell5
        | EffectId::BeginSpell6
        | EffectId::BeginSpell7
        | EffectId::BeginSpellRed
        | EffectId::BeginSpellWhite
        | EffectId::BeginSpellN => EffectSpec::Custom,

        EffectId::BeginAsura
        | EffectId::BeginAsura1
        | EffectId::BeginAsura2
        | EffectId::BeginAsura3
        | EffectId::BeginAsura4
        | EffectId::BeginAsura5
        | EffectId::BeginAsura6
        | EffectId::BeginAsura7
        | EffectId::BeginAsura11 => EffectSpec::Custom,

        EffectId::SoulLink => EffectSpec::Custom,

        EffectId::GrandCross | EffectId::GrandCross2 => EffectSpec::Custom,

        EffectId::SaintWing => EffectSpec::Custom,

        EffectId::Chookgi | EffectId::Chookgi2 | EffectId::Chookgi3 => EffectSpec::Custom,

        EffectId::Sakura | EffectId::Maple => EffectSpec::Custom,

        EffectId::Pokjuk => EffectSpec::Custom,
        EffectId::PokjukSound => EffectSpec::Custom,

        EffectId::FirstAid => EffectSpec::Custom,

        EffectId::WarpZone
        | EffectId::WarpZone2
        | EffectId::Level99
        | EffectId::Level992
        | EffectId::Level993
        | EffectId::Level994
        | EffectId::Level995
        | EffectId::Level996
        | EffectId::MapGhost
        | EffectId::IceWall
        | EffectId::EarthSpike
        | EffectId::Hyousensou
        | EffectId::Grimtooth
        | EffectId::GrimtoothAtk
        | EffectId::MapPillar
        | EffectId::MapPillar2
        | EffectId::MapPillar3
        | EffectId::MapPillar4 => EffectSpec::Custom,

        EffectId::Barrier => EffectSpec::Custom,
        EffectId::Banjjakii => EffectSpec::Custom,
        EffectId::Sphere => EffectSpec::Custom,
        EffectId::RemoveTrap => EffectSpec::Custom,
        EffectId::TurnUndead => EffectSpec::Custom,
        EffectId::FirePillarOn => EffectSpec::Custom,
        EffectId::HitDark | EffectId::DarkAttack => EffectSpec::Custom,
        EffectId::SpearBmr => EffectSpec::Custom,
        EffectId::WaterBall2 => EffectSpec::Custom,

        EffectId::SpringTrap => EffectSpec::Str {
            file: "spring",
            duration_ms: default_duration_ms(id),
            repeat: false,
        },

        EffectId::FireWall => EffectSpec::Str {
            file: str_aliases(id)[0],
            duration_ms: GROUND_UNIT_DURATION_MS,
            repeat: true,
        },

        EffectId::BowlingBash => EffectSpec::Custom,

        EffectId::DragonSmoke => EffectSpec::Custom,
        EffectId::OverThrust => EffectSpec::Custom,
        EffectId::MakeBlur => EffectSpec::Custom,
        EffectId::EnergyCoat => EffectSpec::Custom,
        EffectId::CallZone => EffectSpec::Custom,
        EffectId::GroundSample => EffectSpec::Custom,

        EffectId::PotionPillar => EffectSpec::Custom,
        EffectId::Revive => EffectSpec::Custom,
        EffectId::Pierce => EffectSpec::Custom,
        EffectId::PotionBerserk => EffectSpec::Custom,
        EffectId::PotionCon => EffectSpec::Custom,
        EffectId::Potion => EffectSpec::Custom,

        EffectId::GlassWall2 => EffectSpec::Custom,
        EffectId::Providence => EffectSpec::Custom,
        EffectId::Kouenka => EffectSpec::Custom,

        EffectId::Blind
        | EffectId::Devil1
        | EffectId::Devil2
        | EffectId::Devil3
        | EffectId::Devil4
        | EffectId::Devil5
        | EffectId::Devil6
        | EffectId::Devil7
        | EffectId::Devil8
        | EffectId::Devil9
        | EffectId::Devil10
        | EffectId::DevilRed
        | EffectId::Poison
        | EffectId::CrystalBlue => EffectSpec::Custom,
        EffectId::Bleeding => EffectSpec::Custom,

        EffectId::LineLink => EffectSpec::Custom,
        EffectId::LineLink2 => EffectSpec::Custom,
        EffectId::LineLink3 => EffectSpec::Custom,

        _ => bucket_default(id),
    })
}

pub fn custom_duration_ms(id: EffectId) -> u32 {
    match id {
        EffectId::Warp => warp::TOTAL_DURATION_MS,
        EffectId::Damage1 | EffectId::Damage12 | EffectId::Damage13 => 500,
        EffectId::MagnumBreak => magnum_break::TOTAL_DURATION_MS,
        EffectId::Magnum2 => dome_ring::MAGNUM2_TOTAL_DURATION_MS,
        EffectId::GiExplosion => dome_ring::GI_EXPLOSION_TOTAL_DURATION_MS,
        EffectId::ThunderStorm2 => thunderstorm2::TOTAL_DURATION_MS,
        EffectId::M02 => m_ef02::TOTAL_DURATION_MS,
        EffectId::Kaizel => slash::TOTAL_DURATION_MS,
        EffectId::StopEffect => slash::STOPEFFECT_DURATION_MS,
        EffectId::Angel2 | EffectId::Angel3 => super_angel::TOTAL_DURATION_MS,
        EffectId::Guard | EffectId::Guard2 | EffectId::Guard3 => guard::TOTAL_DURATION_MS,
        EffectId::StormKick
        | EffectId::StormKick1
        | EffectId::StormKick2
        | EffectId::StormKick3
        | EffectId::StormKick6
        | EffectId::StormKick7 => storm_kick::TOTAL_DURATION_MS,
        EffectId::Peong => peong::TOTAL_DURATION_MS,
        EffectId::StormKick4 | EffectId::StormKick5 => peong_up::TOTAL_DURATION_MS,
        EffectId::ChemicalProtection => chemical::CHEMICALPROTECTION.total_duration_ms(),
        EffectId::MgAttack2 => chemical::MGATTACK2.total_duration_ms(),
        EffectId::Chemical2 => chemical::CHEMICAL2.total_duration_ms(),
        EffectId::Chemical2Dash => chemical::CHEMICAL2DASH.total_duration_ms(),
        EffectId::Chemical3 => chemical::CHEMICAL3.total_duration_ms(),
        EffectId::Chemical4 => chemical::CHEMICAL4.total_duration_ms(),
        EffectId::Smatk1 => chemical::SMATK1.total_duration_ms(),
        EffectId::Smatk2 => chemical::SMATK2.total_duration_ms(),
        EffectId::Smatk3 => chemical::SMATK3.total_duration_ms(),
        EffectId::Smatk4 => chemical::SMATK4.total_duration_ms(),
        EffectId::Stin => stin::STIN.total_duration_ms(),
        EffectId::SoulBreaker | EffectId::SoulBreaker2 => soul_breaker::TOTAL_DURATION_MS,
        EffectId::TeiHit2 | EffectId::BackStap => teihit::TOTAL_DURATION_MS,
        EffectId::TripleAttack => tripleattack::TRIPLEATTACK.total_duration_ms(),
        EffectId::TripleAttack2 => tripleattack::TRIPLEATTACK2.total_duration_ms(),
        EffectId::TripleAttack3 => tripleattack::TRIPLEATTACK3.total_duration_ms(),
        EffectId::SphereWind => spherewind::SPHEREWIND.total_duration_ms(),
        EffectId::SphereWind2 => spherewind::SPHEREWIND2.total_duration_ms(),
        EffectId::SphereWind3 => spherewind::SPHEREWIND3.total_duration_ms(),
        EffectId::Baby => spherewind::BABY.total_duration_ms(),
        EffectId::Stin2 => stin::STIN2.total_duration_ms(),
        EffectId::Stin4 => stin::STIN4.total_duration_ms(),
        EffectId::Stin5 => stin::STIN5.total_duration_ms(),
        EffectId::Stin3 => sma::STIN3_TOTAL_DURATION_MS,
        EffectId::Sma => sma::SMA_TOTAL_DURATION_MS,
        EffectId::Sma2 => sma::SMA2_TOTAL_DURATION_MS,
        EffectId::Sma3 => particle_up::SMA3_TOTAL_DURATION_MS,
        EffectId::ThrowItem
        | EffectId::ThrowItem2
        | EffectId::ThrowItem3
        | EffectId::ThrowItem4
        | EffectId::ThrowItem5
        | EffectId::ThrowItem6
        | EffectId::ThrowItem7
        | EffectId::ThrowItem8
        | EffectId::ThrowItem9
        | EffectId::ThrowItem10 => throw_item::TOTAL_DURATION_MS,
        EffectId::RgCoin => rg_coin::RG_COIN.total_duration_ms(),
        EffectId::RgCoin2 => rg_coin::RG_COIN2.total_duration_ms(),
        EffectId::RgCoin3 => rg_coin::RG_COIN3.total_duration_ms(),
        EffectId::Intimidate => rg_coin::INTIMIDATE.total_duration_ms(),
        EffectId::SummonSlave => summon_slave::TOTAL_DURATION_MS,
        EffectId::BubbleDrop => bubble_drop::TOTAL_DURATION_MS,
        EffectId::Cartter => cartter::TOTAL_DURATION_MS,
        EffectId::IceArrow => magic_bolt::ICE_TOTAL_DURATION_MS,
        EffectId::Tanji
        | EffectId::Tanji2
        | EffectId::AlAttack1
        | EffectId::AlAttack2
        | EffectId::AlAttack3
        | EffectId::AlAttack4
        | EffectId::ShieldBoomerang
        | EffectId::ShieldBoomerang2
        | EffectId::ShieldBoomerang3 => cloud_projectile::TOTAL_DURATION_MS,
        EffectId::Twilight1 | EffectId::Twilight2 | EffectId::Twilight3 => {
            twilight::TOTAL_DURATION_MS
        }
        EffectId::Slim | EffectId::Slim2 | EffectId::Slim3 | EffectId::Pressure => {
            pressure::PRESSURE_TOTAL_DURATION_MS
        }
        EffectId::Hit1 => hit::HIT1_TOTAL_DURATION_MS,
        EffectId::Hit2 => hit2::TOTAL_DURATION_MS,
        EffectId::Hit3 => hit::HIT3_TOTAL_DURATION_MS,
        EffectId::Hit4 => hit::HIT4_TOTAL_DURATION_MS,
        EffectId::Hit5 => hit5_6::HIT5_TOTAL_DURATION_MS,
        EffectId::Hit6 => hit5_6::HIT6_TOTAL_DURATION_MS,
        EffectId::SonicBlowHit => sonicblowhit::TOTAL_DURATION_MS,
        EffectId::CartRevolution => cartrevolution::TOTAL_DURATION_MS,
        EffectId::Napalmvalcan => napalmvalcan::TOTAL_DURATION_MS,
        EffectId::StormGust => stormgust::TOTAL_DURATION_MS,
        EffectId::BottomSanc => bottom_sanctuary_pillar::TOTAL_DURATION_MS,
        EffectId::Bash => bash::TOTAL_DURATION_MS,
        EffectId::HasteUp => hasteup::TOTAL_DURATION_MS,
        EffectId::Flasher => flasher::TOTAL_DURATION_MS,
        EffectId::Blessing => blessing::TOTAL_DURATION_MS,
        EffectId::HealSp => healsp::TOTAL_DURATION_MS,
        EffectId::Portal => portal::TOTAL_DURATION_MS,
        EffectId::Portal2 | EffectId::Portal3 => portal2::TOTAL_DURATION_MS,
        EffectId::Portal4 | EffectId::Portal5 => portal_wind::TOTAL_DURATION_MS,
        EffectId::Mgdef1 | EffectId::Mgdef2 | EffectId::Mgdef3 | EffectId::Mgdef4 => {
            portal_wind::TOTAL_DURATION_MS
        }
        EffectId::HalfSphere => attack_energy::HALFSPHERE_DURATION_MS,
        EffectId::AttackEnergy => attack_energy::ATTACKENERGY_DURATION_MS,
        EffectId::AttackEnergy2 => attack_energy::ATTACKENERGY2_DURATION_MS,
        EffectId::BigPortal => big_portal::TOTAL_DURATION_MS,
        EffectId::BigPortal2 => big_portal::TOTAL_DURATION_MS_PERSISTENT,
        EffectId::ReadyPortal => ready_portal::TOTAL_DURATION_MS,
        EffectId::Teleportation => teleportation::TOTAL_DURATION_MS,
        EffectId::SprayPond => spraypond::TOTAL_DURATION_MS,
        EffectId::GlassWall => glasswall::TOTAL_DURATION_MS,
        EffectId::Endure => endure::TOTAL_DURATION_MS,
        EffectId::Enhance => enhance::TOTAL_DURATION_MS,
        EffectId::Entry => entry::TOTAL_DURATION_MS,
        EffectId::Exit => exit_effect::TOTAL_DURATION_MS,
        EffectId::FireArrow => magic_bolt::FIRE_TOTAL_DURATION_MS,
        EffectId::FireBall => fireball::TOTAL_DURATION_MS,
        EffectId::SoulStrike => soul_strike::TOTAL_DURATION_MS,
        EffectId::SoulStrike2 => soul_strike::TOTAL_DURATION_MS,
        EffectId::BloodDrain => energy_drain::BLOOD_DRAIN.total_duration_ms(),
        EffectId::EnergyDrain => energy_drain::ENERGY_DRAIN.total_duration_ms(),
        EffectId::EnergyDrain2 => energy_drain::ENERGY_DRAIN2.total_duration_ms(),
        EffectId::EnergyDrain3 => energy_drain::ENERGY_DRAIN3.total_duration_ms(),
        EffectId::Yufitel => yupitel::TOTAL_DURATION_MS,
        EffectId::BlitzBeat => blitzbeat::TOTAL_DURATION_MS,
        EffectId::WaterBall => waterball::TOTAL_DURATION_MS,
        EffectId::FireIvy => fireivy::TOTAL_DURATION_MS,
        EffectId::Detecting => detecting::TOTAL_DURATION_MS,
        EffectId::TopRank => 99990,
        EffectId::Party => 99990,
        EffectId::CurseAttack => curseattack::TOTAL_DURATION_MS,
        EffectId::MapMagicZone | EffectId::MapMagicZone2 | EffectId::Glow4 => {
            mapzone::TOTAL_DURATION_MS
        }
        EffectId::Waterfall
        | EffectId::Waterfall90
        | EffectId::WaterfallSmall
        | EffectId::WaterfallSmall90
        | EffectId::WaterfallT2
        | EffectId::WaterfallT290
        | EffectId::WaterfallSmallT2
        | EffectId::WaterfallSmallT290
        | EffectId::BlueFall
        | EffectId::BlueFall90
        | EffectId::FastBlueFall
        | EffectId::FastBlueFall90 => 4294967295,
        EffectId::Cloud
        | EffectId::Cloud2
        | EffectId::Cloud3
        | EffectId::Cloud4
        | EffectId::Cloud5
        | EffectId::Cloud6
        | EffectId::Cloud7
        | EffectId::Cloud8 => 4294967295,
        EffectId::NapalmBeat => napalmbeat::TOTAL_DURATION_MS,
        EffectId::SandWind => sandwind::TOTAL_DURATION_MS,
        EffectId::HeavensDrive => heavensdrive::TOTAL_DURATION_MS,
        EffectId::Bottom | EffectId::Bottom2 => bottom_box::TOTAL_DURATION_MS,
        EffectId::Cone => cone::TOTAL_DURATION_MS,
        EffectId::FlowerCast => flowercast::TOTAL_DURATION_MS,
        EffectId::Yufitelhit | EffectId::Yufitel2 => yufitel_hit::TOTAL_DURATION_MS,
        EffectId::TextureFalling => {
            texture_falling::total_duration_ms(&texture_falling::TEXTURE_FALLING)
        }
        EffectId::TwoHandQuicken | EffectId::SpearQuicken | EffectId::Lkconcentration => {
            body_buff::TOTAL_DURATION_MS
        }
        EffectId::Bunsinjyutsu => body_buff::TOTAL_DURATION_MS,
        EffectId::QuakeBody => quakebody::total_duration_ms(&quakebody::QUAKEBODY),
        EffectId::QuakeBody2 => quakebody::total_duration_ms(&quakebody::QUAKEBODY2),
        EffectId::QuakeBody3 => quakebody::total_duration_ms(&quakebody::QUAKEBODY3),
        EffectId::QuakeBody4 => quakebody::total_duration_ms(&quakebody::QUAKEBODY4),
        EffectId::RedBody => body_tint::REDBODY.total_duration_ms(),
        EffectId::TransBlueBody => body_tint::TRANSBLUEBODY.total_duration_ms(),
        EffectId::PinkBody => body_tint::PINKBODY.total_duration_ms(),
        EffectId::LinkLight => body_tint::LINKLIGHT.total_duration_ms(),
        EffectId::MagicCrasher => body_tint::MAGICCRASHER.total_duration_ms(),
        EffectId::MagicCrasher2 => body_tint::MAGICCRASHER2.total_duration_ms(),
        EffectId::HitBody => body_tint::HITBODY.total_duration_ms(),
        EffectId::FalconAssault => body_tint::FALCONASSAULT.total_duration_ms(),
        // Tint-flicker family (colour ↔ white per frame) — Custom; aliases removed.
        EffectId::ChemicalBody => body_tint::CHEMICALBODY.total_duration_ms(),
        EffectId::PierceBody => body_tint::PIERCEBODY.total_duration_ms(),
        EffectId::Memorize => body_tint::MEMORIZE.total_duration_ms(),
        EffectId::DoubleCastBody => body_tint::DOUBLECASTBODY.total_duration_ms(),
        EffectId::GreenBody => body_tint::GREENBODY.total_duration_ms(),
        EffectId::Shrink => body_tint::SHRINK.total_duration_ms(),
        EffectId::RejectSword => body_tint::REJECTSWORD.total_duration_ms(),
        EffectId::BlueBody => body_tint::BLUEBODY.total_duration_ms(),
        EffectId::RedLightBody => body_tint::REDLIGHTBODY.total_duration_ms(),
        EffectId::RedHit => body_tint::REDHIT.total_duration_ms(),
        EffectId::BlueHit => body_tint::BLUEHIT.total_duration_ms(),
        EffectId::MadnessBlue => body_tint::MADNESSBLUE.total_duration_ms(),
        EffectId::MadnessRed => body_tint::MADNESSRED.total_duration_ms(),
        EffectId::PressedBody => squarebody::pressed_total_duration_ms(),
        EffectId::KickedBody => squarebody::kicked_total_duration_ms(),
        EffectId::ReflectBody => multibody::REFLECTBODY.total_duration_ms(),
        EffectId::Assumptio => multibody::ASSUMPTIO.total_duration_ms(),
        EffectId::LightBlade => multibody::LIGHTBLADE.total_duration_ms(),
        EffectId::AuraBlade2 => multibody::LIGHTSWORD.total_duration_ms(),
        EffectId::DaSpace => multibody::LIGHTSWORD.total_duration_ms(),
        EffectId::UndeadBody => multibody::UNDEADBODY.total_duration_ms(),
        EffectId::AcidDemon => aciddemon::TOTAL_DURATION_MS,
        EffectId::Rainbow => rainbow::TOTAL_DURATION_MS,
        EffectId::Agiup => agiup::TOTAL_DURATION_MS,
        EffectId::LightSphere => light_sphere::lightsphere_duration_ms(),
        EffectId::LightSphere2 => light_sphere::LIGHTSPHERE2_DURATION_MS,
        EffectId::FrostDiver => frost_diver::total_duration_ms(&frost_diver::FROSTDIVER),
        EffectId::FrostDiver2 => frost_diver::total_duration_ms(&frost_diver::FROSTDIVER2),
        EffectId::Sight => sight::total_duration_ms(&sight::SIGHT),
        EffectId::Ruwach => sight::total_duration_ms(&sight::RUWACH),
        EffectId::Sight2 => 9999990,
        EffectId::IncAgility | EffectId::DecAgility | EffectId::IncAgiDex => {
            status_up::TOTAL_DURATION_MS
        }
        EffectId::LandProtector => volcano::LANDPROTECTOR.total_duration_ms(),
        EffectId::Volcano => volcano::VOLCANO.total_duration_ms(),
        EffectId::Deluge => volcano::DELUGE.total_duration_ms(),
        EffectId::ViolentGale => volcano::VIOLENTGALE.total_duration_ms(),
        EffectId::Ganbantein => volcano::GANBANTEIN.total_duration_ms(),
        EffectId::GumGang3 => volcano::GUMGANG3.total_duration_ms(),
        EffectId::GumGang2 => gumgang2::TOTAL_DURATION_MS,
        EffectId::GumGang => gumgang::GUMGANG.total_duration_ms(),
        EffectId::SteelBody => gumgang::STEELBODY.total_duration_ms(),
        EffectId::GumGangNpc => gumgang::GUMGANGNPC.total_duration_ms(),
        EffectId::DoubleGumGang => gumgang::DOUBLE_RED.total_duration_ms(),
        EffectId::DoubleGumGang2 => gumgang::DOUBLE_WHITE.total_duration_ms(),
        EffectId::DoubleGumGang3 => gumgang::DOUBLE_BLUE.total_duration_ms(),
        EffectId::Defender => defender::TOTAL_DURATION_MS,
        EffectId::ReflectShield => defender::TOTAL_DURATION_MS,
        EffectId::Heal => heal::HEAL.total_duration_ms(),
        EffectId::Heal2 => heal::HEAL2.total_duration_ms(),
        EffectId::Heal3 => heal::SMDEF.total_duration_ms(),
        EffectId::Heal4 => heal::HEAL4.total_duration_ms(),
        EffectId::AbsorbSpirits => heal::ABSORBSPIRITS.total_duration_ms(),
        EffectId::Exit2 => heal::EXIT2.total_duration_ms(),
        EffectId::Entry2 => heal::ENTRY2.total_duration_ms(),
        EffectId::Smdef => heal::SMDEF.total_duration_ms(),
        EffectId::Teleportation2 => heal::TELEPORTATION2.total_duration_ms(),
        EffectId::HeartCasting => heartcasting::TOTAL_DURATION_MS,
        EffectId::ColorPaper => colorpaper::TOTAL_DURATION_MS,
        EffectId::ReadyPortal2 => portal2::READYPORTAL2_DURATION_MS,
        EffectId::CoupleCasting | EffectId::HomunCasting => couple_casting::TOTAL_DURATION_MS,
        EffectId::WindBuff => 4294967295,
        EffectId::Wind => wind::TOTAL_DURATION_MS,
        EffectId::Bash3d
        | EffectId::Bash3d2
        | EffectId::Bash3d3
        | EffectId::Bash3d4
        | EffectId::Bash3d5 => bash3d::TOTAL_DURATION_MS,
        EffectId::TrueSight => bash3d::TOTAL_DURATION_MS,
        EffectId::BeginSpell => begin_spell::TOTAL_DURATION_MS,
        EffectId::AuraBlade => aura_blade::TOTAL_DURATION_MS,
        EffectId::BeginSpell2
        | EffectId::BeginSpell3
        | EffectId::BeginSpell4
        | EffectId::BeginSpell5
        | EffectId::BeginSpell7
        | EffectId::BeginSpell8 => cast_circle::TOTAL_DURATION_MS,
        EffectId::BeginSpell6 => begin_spell_6::TOTAL_DURATION_MS,
        EffectId::BeginSpellRed | EffectId::BeginSpellWhite => color_casting::TOTAL_DURATION_MS,
        EffectId::BeginSpellN => u32::MAX,
        EffectId::BeginAsura
        | EffectId::BeginAsura1
        | EffectId::BeginAsura2
        | EffectId::BeginAsura3
        | EffectId::BeginAsura4
        | EffectId::BeginAsura5
        | EffectId::BeginAsura6
        | EffectId::BeginAsura7
        | EffectId::BeginAsura11 => begin_asura::TOTAL_DURATION_MS,
        EffectId::SoulLink => soullink::TOTAL_DURATION_MS,
        EffectId::GrandCross | EffectId::GrandCross2 => grandcross::TOTAL_DURATION_MS,
        EffectId::SaintWing => saintwing::TOTAL_DURATION_MS,
        EffectId::Chookgi | EffectId::Chookgi2 | EffectId::Chookgi3 => chookgi::TOTAL_DURATION_MS,
        EffectId::Sakura | EffectId::Maple => sakura::TOTAL_DURATION_MS,
        EffectId::Pokjuk => pokjuk::TOTAL_DURATION_MS,
        EffectId::PokjukSound => u32::MAX,
        EffectId::FirstAid => firstaid::TOTAL_DURATION_MS,
        EffectId::EarthSpike | EffectId::Hyousensou => 2000,
        EffectId::WarpZone => 2500,
        EffectId::Grimtooth => grimtooth::TOTAL_DURATION_MS,
        EffectId::GrimtoothAtk => grimtooth_atk::TOTAL_DURATION_MS,
        EffectId::MapPillar
        | EffectId::MapPillar2
        | EffectId::MapPillar3
        | EffectId::MapPillar4 => 9990,
        EffectId::IceWall => 99990,
        EffectId::WarpZone2
        | EffectId::Level99
        | EffectId::Level992
        | EffectId::Level993
        | EffectId::Level994
        | EffectId::Level995
        | EffectId::Level996
        | EffectId::MapGhost => 4294967295,
        EffectId::Barrier => barrier::TOTAL_DURATION_MS,
        EffectId::Banjjakii => banjjakii::TOTAL_DURATION_MS,
        EffectId::Sphere => orbit_burst::SPHERE_TOTAL_DURATION_MS,
        EffectId::RemoveTrap => orbit_burst::REMOVETRAP_TOTAL_DURATION_MS,
        EffectId::TurnUndead => turnundead::TOTAL_DURATION_MS,
        EffectId::FirePillarOn => firepillaron::TOTAL_DURATION_MS,
        EffectId::HitDark | EffectId::DarkAttack => hitdark::TOTAL_DURATION_MS,
        EffectId::SpearBmr => spearbmr::TOTAL_DURATION_MS,
        EffectId::WaterBall2 => waterball2::TOTAL_DURATION_MS,
        EffectId::BowlingBash => bowling_bash::TOTAL_DURATION_MS,
        EffectId::DragonSmoke => dragonsmoke::TOTAL_DURATION_MS,
        EffectId::OverThrust => overthrust::TOTAL_DURATION_MS,
        EffectId::MakeBlur => body_buff::TOTAL_DURATION_MS,
        EffectId::EnergyCoat => body_buff::TOTAL_DURATION_MS,
        EffectId::CallZone => callzone::TOTAL_DURATION_MS,
        EffectId::GroundSample => ground_sample::TOTAL_DURATION_MS,
        EffectId::PotionPillar => potion_pillar::TOTAL_DURATION_MS,
        EffectId::Revive => revive::TOTAL_DURATION_MS,
        EffectId::Pierce => pierce::TOTAL_DURATION_MS,
        EffectId::PotionBerserk => potion_berserk::TOTAL_DURATION_MS,
        EffectId::PotionCon => potion_con::CONCENTRATION_DURATION_MS,
        EffectId::Potion => potion_con::AWAKENING_DURATION_MS,
        EffectId::GlassWall2 => glasswall2::TOTAL_DURATION_MS,
        EffectId::Providence => providence::TOTAL_DURATION_MS,
        EffectId::Kouenka => kouenka::TOTAL_DURATION_MS,
        EffectId::Blind
        | EffectId::Devil1
        | EffectId::Devil2
        | EffectId::Devil3
        | EffectId::Devil4
        | EffectId::Devil5
        | EffectId::Devil6
        | EffectId::Devil7
        | EffectId::Devil8
        | EffectId::Devil9
        | EffectId::Devil10
        | EffectId::DevilRed
        | EffectId::Poison
        | EffectId::CrystalBlue => fullscreen_overlay::PERSISTENT_DURATION_MS,
        EffectId::Bleeding => fullscreen_overlay::PULSE_DURATION_MS,
        EffectId::LineLink => linelink::LINELINK_DURATION_MS,
        EffectId::LineLink2 => linelink::LINELINK2_DURATION_MS,
        EffectId::LineLink3 => linelink::LINELINK3_DURATION_MS,

        EffectId::SonicBlow => 400,
        EffectId::BabyBodyBack
        | EffectId::BlackNumber
        | EffectId::BlueNumber
        | EffectId::FireSplashHit
        | EffectId::GreenNumber
        | EffectId::PinkNumber
        | EffectId::PurpleNumber
        | EffectId::RedNumber
        | EffectId::SpinedBody
        | EffectId::WhiteNumber
        | EffectId::YellowNumber => 500,
        EffectId::ColdHit => 550,
        EffectId::BlueCasting | EffectId::DarkCasting | EffectId::LandBody => 600,
        EffectId::TaeReady => 850,
        EffectId::SpinedBody2 => 900,
        EffectId::Chaingeholy
        | EffectId::ChangeCold
        | EffectId::ChangeDark
        | EffectId::ChangeEarth
        | EffectId::ChangeFire
        | EffectId::ChangeFlame
        | EffectId::ChangePoison
        | EffectId::ChangeWind
        | EffectId::Ef4WayBody
        | EffectId::JumpKick => 1000,
        EffectId::Electric2 | EffectId::HitLine7 => 1500,
        EffectId::Fvoice | EffectId::TempFail | EffectId::TempOk | EffectId::Wink => 1667,
        EffectId::BlackDevil
        | EffectId::HitLine
        | EffectId::HitLine2
        | EffectId::HitLine3
        | EffectId::HitTexture
        | EffectId::SmaReady => 2000,
        EffectId::HitLine4 | EffectId::HitLine5 | EffectId::SightRasher => 2500,
        EffectId::Electric
        | EffectId::Hated2
        | EffectId::HitLine6
        | EffectId::HpTime
        | EffectId::ItemLight
        | EffectId::SprinkleSand
        | EffectId::SpTime
        | EffectId::TeiHit1
        | EffectId::TeiHit1x
        | EffectId::TeiHit3 => 3000,
        EffectId::NpcSlowCast => 3100,
        EffectId::LockOn => 3333,
        EffectId::Foot
        | EffectId::Foot2
        | EffectId::Foot3
        | EffectId::Foot4
        | EffectId::Foot5
        | EffectId::Foot6 => 3400,
        EffectId::TarotCard1
        | EffectId::TarotCard10
        | EffectId::TarotCard11
        | EffectId::TarotCard12
        | EffectId::TarotCard13
        | EffectId::TarotCard14
        | EffectId::TarotCard2
        | EffectId::TarotCard3
        | EffectId::TarotCard4
        | EffectId::TarotCard5
        | EffectId::TarotCard6
        | EffectId::TarotCard7
        | EffectId::TarotCard8
        | EffectId::TarotCard9 => 4067,
        EffectId::Hated | EffectId::JumpBody => 5000,
        EffectId::Bat | EffectId::Bat2 | EffectId::Ghost => 40000,
        EffectId::BottomMag | EffectId::VenomDust2 => 99990,
        EffectId::BottomGospel => 199990,
        EffectId::BottomAppleIdun
        | EffectId::BottomAssassinCross
        | EffectId::BottomBasilica
        | EffectId::BottomDe
        | EffectId::BottomDissonance
        | EffectId::BottomDontForgetMe
        | EffectId::BottomDrumBattlefield
        | EffectId::BottomEternalChaos
        | EffectId::BottomEvilLand
        | EffectId::BottomFogWall
        | EffectId::BottomFortuneKiss
        | EffectId::BottomHermode
        | EffectId::BottomHumming
        | EffectId::BottomIntoAbyss
        | EffectId::BottomLa
        | EffectId::BottomLullaby
        | EffectId::BottomPoemBragi
        | EffectId::BottomRichManKim
        | EffectId::BottomRingnibelungen
        | EffectId::BottomRokisweil
        | EffectId::BottomRunner
        | EffectId::BottomServiceForYou
        | EffectId::BottomSiegfried
        | EffectId::BottomSpider
        | EffectId::BottomSuiton
        | EffectId::BottomTransfer
        | EffectId::BottomUglyDance
        | EffectId::BottomVi
        | EffectId::BottomVo
        | EffectId::BottomWhistle
        | EffectId::Gravitation => 299990,
        EffectId::ForestLight
        | EffectId::ForestLight2
        | EffectId::ForestLight3
        | EffectId::ForestLight4 => 600000,
        EffectId::AsuraBody
        | EffectId::BabyBody
        | EffectId::BabyBody2
        | EffectId::GiantBody
        | EffectId::GiantBody2 => 999990,
        EffectId::Dust
        | EffectId::Glow1
        | EffectId::Glow11
        | EffectId::Glow12
        | EffectId::Glow2
        | EffectId::Green993
        | EffectId::Green995
        | EffectId::Green996
        | EffectId::TorchGreen
        | EffectId::TorchPurple
        | EffectId::TorchRed => 4294967295,

        _ => 0,
    }
}

pub fn spawn_camera_shake(id: EffectId) -> Option<CameraShake> {
    let (amplitude, duration_ms) = match id {
        EffectId::ScreenQuake => (1.5, 1667),
        EffectId::NpcEarthquake => (2.2, 1300),
        EffectId::DragonFear => (1.0, 650),
        EffectId::TeiHit1x => (1.0, 650),
        EffectId::GumGang2 => (1.0, 650),
        EffectId::HitLine => (1.0, 650),
        EffectId::HitLine2 => (1.0, 650),
        EffectId::Bash3d2 => (1.0, 650),
        _ => return None,
    };
    Some(CameraShake {
        amplitude,
        duration_ms,
    })
}

fn spr_body_recolor(id: EffectId) -> Option<SprBodyRecolor> {
    match id {
        EffectId::Edp => Some(SprBodyRecolor {
            window_frames: (0, 80),
            rgb: [255, 0, 255],
        }),
        _ => None,
    }
}

fn bucket_default(id: EffectId) -> EffectSpec {
    if let Some(def) = spr_def(id) {
        return EffectSpec::Spr {
            sprite: def.sprite,
            duration_ms: default_duration_ms(id),
            size_scale: def.size_scale,
            anim_speed: def.anim_speed,
            repeat: def.repeat,
            tint: def.tint,
            pos_y: def.pos_y,
            action_index: def.action,
            no_depth: def.no_depth,
            clip_offset: def.clip_offset,
        };
    }
    if let Some((sprite, burst)) = spr_burst_params(id) {
        return EffectSpec::SprBurst {
            sprite,
            duration_ms: default_duration_ms(id),
            burst,
            body_recolor: spr_body_recolor(id),
        };
    }
    if !str_aliases(id).is_empty() {
        return default_str_spec(id);
    }
    if is_noop_bucket(id) {
        return EffectSpec::Noop;
    }
    if is_custom_bucket(id) {
        EffectSpec::Custom
    } else {
        EffectSpec::Noop
    }
}

fn default_str_spec(id: EffectId) -> EffectSpec {
    let duration_ms = default_duration_ms(id);
    let file = str_aliases(id)[0];
    EffectSpec::Str {
        file,
        duration_ms,
        repeat: false,
    }
}

const GROUND_UNIT_DURATION_MS: u32 = 99990;

fn default_duration_ms(id: EffectId) -> u32 {
    match id {
        EffectId::Coin => 1000,
        EffectId::Steal => 500,
        EffectId::Pattack => 1000,
        EffectId::Detoxication => 1000,
        EffectId::StoneCurse => 9990,
        EffectId::FireWall => 400,
        EffectId::LightBolt => 2000,
        EffectId::ThunderStorm => 1040,
        EffectId::Aqua => 1667,
        EffectId::Signum => 9990,
        EffectId::Angelus => 9990,
        EffectId::Smoke => 500,
        EffectId::Firefly => 2333,
        EffectId::Torch => 4167,
        EffectId::FireHit => 500,
        EffectId::WindHit => 400,
        EffectId::PoisonHit => 500,
        EffectId::ArrowShot => 9990,
        EffectId::Invenom => 9990,
        EffectId::Cure => 9990,
        EffectId::Provoke => 9990,
        EffectId::Mvp => 9990,
        EffectId::SkidTrap => 99990,
        EffectId::BrandishSpear => 9990,
        EffectId::Gloria => 9990,
        EffectId::Magnificat => 9990,
        EffectId::Resurrection => 9990,
        EffectId::Recovery => 9990,
        EffectId::Sanctuary => 9990,
        EffectId::Impositio => 9990,
        EffectId::LexAeterna => 9990,
        EffectId::Aspersio => 9990,
        EffectId::LexDivina => 9990,
        EffectId::Suffragium => 9990,
        EffectId::Lord => 99990,
        EffectId::Benedictio => 99990,
        EffectId::MeteorStorm => 99990,
        EffectId::Yufitelhit => 2500,
        EffectId::Quagmire => 1500,
        EffectId::FirePillar => 99990,
        EffectId::FirePillarBomb => 99990,
        EffectId::RepairWeapon => 99990,
        EffectId::CrashEarth => 99990,
        EffectId::Perfection => 9990,
        EffectId::MaxPower => 9990,
        EffectId::BlastMine => 2500,
        EffectId::BlastMineBomb => 99990,
        EffectId::Claymore => 99990,
        EffectId::Freezing => 99990,
        EffectId::Bubble => 99990,
        EffectId::GasPush => 99990,
        EffectId::SpringTrap => 99990,
        EffectId::Kyrie => 9990,
        EffectId::Magnus => 99990,
        EffectId::Cloaking => 2500,
        EffectId::VenomDust => 99990,
        EffectId::EnchantPoison => 2500,
        EffectId::PoisonReact => 99990,
        EffectId::PoisonReact2 => 99990,
        EffectId::Splasher => 99990,
        EffectId::AutoCounter => 1000,
        EffectId::Freeze => 99990,
        EffectId::Freezed => 99990,
        EffectId::IceCrash => 99990,
        EffectId::SlowPoison => 1333,
        EffectId::Sandman => 99990,
        EffectId::Pneuma => 99990,
        EffectId::SonicBlow2 => 9990,
        EffectId::Brandish2 => 9990,
        EffectId::ShockWave => 327970,
        EffectId::ShockWaveHit => 9990,
        EffectId::EarthHit => 9990,
        EffectId::PierceSelf => 9990,
        EffectId::BowlingSelf => 9990,
        EffectId::SpearStabSelf => 9990,
        EffectId::SpearBmrSelf => 9990,
        EffectId::HolyHit => 1000,
        EffectId::Concentration => 9990,
        EffectId::Refineok => 9990,
        EffectId::RefineFail => 9990,
        EffectId::JobChange => 9990,
        EffectId::Lvup => 9990,
        EffectId::Joblvup => 9990,
        EffectId::Snow => 4294967295,
        EffectId::TamingSuccess => 9990,
        EffectId::TamingFailed => 9990,
        EffectId::MentalBreak => 99990,
        EffectId::MagicalAttHit => 99990,
        EffectId::SuiExplosion => 99990,
        EffectId::Suicide => 99990,
        EffectId::ComboAttack1 => 99990,
        EffectId::ComboAttack2 => 99990,
        EffectId::ComboAttack3 => 99990,
        EffectId::ComboAttack4 => 99990,
        EffectId::ComboAttack5 => 99990,
        EffectId::GuidedAttack => 99990,
        EffectId::PoisonAttack => 99990,
        EffectId::SilenceAttack => 99990,
        EffectId::StunAttack => 99990,
        EffectId::PetrifyAttack => 99990,
        EffectId::SleepAttack => 99990,
        EffectId::Pong => 99990,
        EffectId::Potion1 => 1000,
        EffectId::Potion2 => 1000,
        EffectId::Potion3 => 1000,
        EffectId::Potion4 => 1000,
        EffectId::Potion5 => 1000,
        EffectId::Potion6 => 1000,
        EffectId::Potion7 => 1000,
        EffectId::Potion8 => 1000,
        EffectId::DarkBreath => 1083,
        EffectId::Deffender => 99990,
        EffectId::Keeping => 99990,
        EffectId::SpellBreaker => 9990,
        EffectId::Dispell => 9990,
        EffectId::MagicRod => 4990,
        EffectId::HolyCross => 4990,
        EffectId::ShieldCharge => 4990,
        EffectId::Devotion => 1500,
        EffectId::FlameLauncher => 9990,
        EffectId::FrostWeapon => 9990,
        EffectId::LightningLoader => 9990,
        EffectId::SeismicWeapon => 9990,
        EffectId::Chimto => 160,
        EffectId::StealCoin => 3000,
        EffectId::StripWeapon => 3000,
        EffectId::StripShield => 3000,
        EffectId::StripArmor => 3000,
        EffectId::StripHelm => 3000,
        EffectId::ChainCombo => 3000,
        EffectId::Demonstration => 999990,
        EffectId::PharmacyOk => 900,
        EffectId::PharmacyFail => 900,
        EffectId::Loud => 3000,
        EffectId::Joblvup50 => 2000,
        EffectId::Vallentine => 1000,
        EffectId::Vallentine2 => 1000,
        EffectId::Angel => 2000,
        EffectId::Devil => 2000,
        EffectId::Meltdown => 2500,
        EffectId::CartBoost => 1500,
        EffectId::SoulBurn => 3333,
        EffectId::SoulChange => 3333,
        EffectId::AirTexture => 1000,
        EffectId::Assumptio2 => 3000,
        EffectId::NpcStop => 999990,
        EffectId::FlowerCast3 => 4000,
        EffectId::Mochi => 1000,
        EffectId::Lamadan => 1000,
        EffectId::Edp => 2000,
        EffectId::Mapae => 1000,
        EffectId::Itempokjuk => 1000,
        EffectId::Ef05Val => 1000,
        EffectId::ItemFast => 1000,
        EffectId::Ro2Year => 2000,
        EffectId::Hflimoon1 => 1000,
        EffectId::Hflimoon2 => 1000,
        EffectId::Hflimoon3 => 1000,
        EffectId::HoUp => 1000,
        EffectId::HamiDefence => 600,
        EffectId::HamiCastle => 1000,
        EffectId::HamiBlood => 1000,
        EffectId::ItemThunder => 1667,
        EffectId::ItemCloud => 1667,
        EffectId::ItemCurse => 1667,
        EffectId::ItemZzz => 1667,
        EffectId::ItemRain => 1667,
        EffectId::M01 => 833,
        EffectId::M03 => 1667,
        EffectId::M04 => 4294967295,
        EffectId::M05 => 1667,
        EffectId::M06 => 1667,
        EffectId::M07 => 1667,
        EffectId::Food01 => 1000,
        EffectId::Food02 => 1000,
        EffectId::Food03 => 1000,
        EffectId::Food04 => 1000,
        EffectId::Food05 => 1000,
        EffectId::Food06 => 1000,
        EffectId::FireHit2 => 500,
        EffectId::NpcStop2 => 999990,
        EffectId::CookingOk => 1000,
        EffectId::CookingFail => 1000,
        EffectId::Hapgyeok => 1000,
        EffectId::Kirikage => 1000,
        EffectId::Tatami => 1000,
        EffectId::Kasumikiri => 1000,
        EffectId::Issen => 1000,
        EffectId::Kaen => 230,
        EffectId::Baku => 1000,
        EffectId::Hyousyouraku => 1000,
        EffectId::Desperado => 2000,
        EffectId::LightningS => 230,
        EffectId::BlindS => 230,
        EffectId::PoisonS => 230,
        EffectId::FreezingS => 230,
        EffectId::FlareS => 230,
        EffectId::RapidShower => 1000,
        EffectId::MagicalBullet => 1000,
        EffectId::SpreadAttack => 1000,
        EffectId::TrackCasting => 1000,
        EffectId::Tracking => 1000,
        EffectId::TripleAction => 1000,
        EffectId::Bullseye => 1000,
        EffectId::NpcEarthquake => 1000,
        EffectId::DragonFear => 280,
        EffectId::WideConfuse => 280,
        EffectId::CriticalWound => 800,
        EffectId::MapSphere => 360000,
        EffectId::PokLove => 1000,
        EffectId::PokWhite => 1000,
        EffectId::PokValen => 1000,
        EffectId::PokBirth => 1000,
        EffectId::PokChristmas => 1000,
        EffectId::MapMagicZone3 => 4294967295,
        EffectId::MapMagicZone4 => 4294967295,
        EffectId::FlowerLeaf => 1000,
        EffectId::MapSphere2 => 0,
        EffectId::AirTexture2 => 1000,
        EffectId::AirTexture3 => 1000,
        EffectId::AirTexture4 => 1000,
        EffectId::EnchantPoisonFlow => 2500,
        EffectId::GreenPop => 4294967295,
        EffectId::LevelUp => 600,
        EffectId::JobLevelUp => 600,
        EffectId::Npcdead => 1000,
        EffectId::ClawAtk => 380,
        EffectId::SwordLight => 600,
        EffectId::Ring4 => 4294967295,
        EffectId::Hit8 => 600,
        EffectId::BlingLine => 400,
        EffectId::BlingLine2 => 400,
        EffectId::SelectRing => 4294967295,
        EffectId::TestEffect => 400,
        EffectId::BlowLine => 4294967295,
        EffectId::Typing => 4294967295,
        EffectId::Aldef2 => 9990,
        EffectId::Aldef3 => 9990,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_with_a_renderer_are_not_shadowed_by_the_noop_bucket() {
        // The level-99 aura's own ring, and the homunculus cast ring, both have
        // renderers; a stale noop entry used to hide them.
        for id in [EffectId::Level994, EffectId::HomunCasting] {
            assert!(
                matches!(effect_spec(id), Some(EffectSpec::Custom)),
                "{id:?} resolves to Noop despite having a renderer"
            );
        }
        assert_eq!(
            custom_duration_ms(EffectId::HomunCasting),
            custom_duration_ms(EffectId::CoupleCasting),
        );
    }

    #[test]
    fn lv99_resolves_to_custom_factory_path() {
        assert!(matches!(
            effect_spec(EffectId::Level99),
            Some(EffectSpec::Custom)
        ));
    }

    #[test]
    fn weather_effects_route_to_their_procedural_impls() {
        assert!(
            matches!(effect_spec(EffectId::Maple), Some(EffectSpec::Custom)),
            "Maple must reach the sakura machinery, not a frozen spr"
        );
        assert!(
            matches!(effect_spec(EffectId::PokjukSound), Some(EffectSpec::Custom)),
            "PokjukSound must hold a silent entry so its SFX schedule fires"
        );
        assert!(
            matches!(
                effect_spec(EffectId::Snow),
                Some(EffectSpec::SprBurst { .. })
            ),
            "Snow stays on the SprBurst path"
        );
    }

    #[test]
    fn known_str_files_resolve() {
        assert!(matches!(
            effect_spec(EffectId::Bubble),
            Some(EffectSpec::Str {
                file: "bubble1",
                ..
            })
        ));
        assert!(matches!(
            effect_spec(EffectId::Lvup),
            Some(EffectSpec::Str {
                file: "LevelUP",
                ..
            })
        ));
        assert!(matches!(
            effect_spec(EffectId::Magnus),
            Some(EffectSpec::Str { file: "Magnus", .. })
        ));
    }

    #[test]
    fn torch_is_an_spr_loop() {
        let Some(EffectSpec::Spr {
            sprite,
            duration_ms,
            size_scale,
            anim_speed,
            repeat,
            tint,
            pos_y,
            ..
        }) = effect_spec(EffectId::Torch)
        else {
            panic!("Torch should resolve to EffectSpec::Spr");
        };
        assert_eq!(sprite, "data/sprite/이팩트/torch_01");
        assert_eq!(duration_ms, 4167);
        assert_eq!(size_scale, 1.0);
        assert_eq!(anim_speed, 1.0);
        assert!(repeat);
        assert_eq!(tint, [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(pos_y, 0.0);
    }

    #[test]
    fn aqua_is_a_one_shot_spr() {
        let Some(EffectSpec::Spr {
            sprite,
            duration_ms,
            size_scale,
            anim_speed,
            repeat,
            tint,
            pos_y,
            ..
        }) = effect_spec(EffectId::Aqua)
        else {
            panic!("Aqua should resolve to EffectSpec::Spr");
        };
        assert_eq!(sprite, "data/sprite/이팩트/성수뜨기");
        assert_eq!(duration_ms, 1667);
        assert_eq!(size_scale, 1.0);
        assert_eq!(anim_speed, 2.0);
        assert!(!repeat);
        assert_eq!(tint, [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(pos_y, -20.0);
    }

    #[test]
    fn item_status_billboards_resolve_to_one_shot_spr() {
        for (id, sprite) in [
            (EffectId::ItemThunder, "data/sprite/이팩트/item_thunder"),
            (EffectId::ItemCloud, "data/sprite/이팩트/item_cloud"),
            (EffectId::ItemCurse, "data/sprite/이팩트/item_curse"),
            (EffectId::ItemZzz, "data/sprite/이팩트/item_zzz"),
            (EffectId::ItemRain, "data/sprite/이팩트/item_rain"),
        ] {
            let Some(EffectSpec::Spr {
                sprite: got,
                duration_ms,
                anim_speed,
                repeat,
                tint,
                ..
            }) = effect_spec(id)
            else {
                panic!("{id:?} should resolve to EffectSpec::Spr");
            };
            assert_eq!(got, sprite, "{id:?} sprite path");
            assert_eq!(duration_ms, 1667, "{id:?} duration");
            assert_eq!(anim_speed, 2.0, "{id:?} anim speed");
            assert!(!repeat, "{id:?} one-shot");
            assert_eq!(tint, [1.0, 1.0, 1.0, 1.0], "{id:?} default tint");
        }
    }

    #[test]
    fn spr_oneshot_batch_resolves() {
        for (id, sprite, anim, dur) in [
            (EffectId::M01, "data/sprite/이팩트/m_ef01", 3.0, 833),
            (EffectId::M03, "data/sprite/이팩트/m_ef03", 4.0, 1667),
            (EffectId::M05, "data/sprite/이팩트/m_ef05", 4.0, 1667),
            (EffectId::M06, "data/sprite/이팩트/m_ef06", 4.0, 1667),
            (EffectId::M07, "data/sprite/이팩트/m_ef07", 4.0, 1667),
            (
                EffectId::PokWhite,
                "data/sprite/이팩트/폭죽_화이트데이",
                4.0,
                1000,
            ),
            (
                EffectId::PokValen,
                "data/sprite/이팩트/폭죽_발렌타인",
                4.0,
                1000,
            ),
        ] {
            let Some(EffectSpec::Spr {
                sprite: got,
                anim_speed,
                repeat,
                duration_ms,
                ..
            }) = effect_spec(id)
            else {
                panic!("{id:?} should resolve to EffectSpec::Spr");
            };
            assert_eq!(got, sprite, "{id:?} sprite");
            assert_eq!(anim_speed, anim, "{id:?} anim speed");
            assert_eq!(duration_ms, dur, "{id:?} duration");
            assert!(!repeat, "{id:?} one-shot");
        }
        assert!(matches!(
            effect_spec(EffectId::M04),
            Some(EffectSpec::Spr { repeat: true, .. })
        ));
        assert!(matches!(
            effect_spec(EffectId::M02),
            Some(EffectSpec::Custom)
        ));
        assert!(matches!(
            effect_spec(EffectId::Kaizel),
            Some(EffectSpec::Custom)
        ));
        assert!(matches!(
            effect_spec(EffectId::Kaahi),
            Some(EffectSpec::Noop)
        ));
    }

    #[test]
    fn vallentine_family_resolves_to_spr_with_correct_action() {
        let Some(EffectSpec::Spr {
            sprite,
            action_index,
            anim_speed,
            repeat,
            ..
        }) = effect_spec(EffectId::Vallentine2)
        else {
            panic!("Vallentine2 should resolve to EffectSpec::Spr");
        };
        assert_eq!(sprite, "data/sprite/이팩트/vallentine");
        assert_eq!(action_index, 1, "Vallentine2 plays ACT action 1");
        assert_eq!(anim_speed, 2.0);
        assert!(!repeat);

        let Some(EffectSpec::Spr {
            sprite,
            action_index,
            anim_speed,
            ..
        }) = effect_spec(EffectId::ItemFast)
        else {
            panic!("Itemfast should resolve to EffectSpec::Spr");
        };
        assert_eq!(sprite, "data/sprite/이팩트/fast");
        assert_eq!(action_index, 0);
        assert_eq!(anim_speed, 4.0);

        assert!(matches!(
            effect_spec(EffectId::Vallentine),
            Some(EffectSpec::Spr {
                action_index: 0,
                ..
            })
        ));
    }

    #[test]
    fn wink_resolves_to_custom_factory_path() {
        assert!(matches!(
            effect_spec(EffectId::Wink),
            Some(EffectSpec::Custom)
        ));
        assert_eq!(custom_duration_ms(EffectId::Wink), 1667);
        assert!(matches!(
            effect_spec(EffectId::Fvoice),
            Some(EffectSpec::Custom)
        ));
        assert_eq!(custom_duration_ms(EffectId::Fvoice), 1667);
    }

    #[test]
    fn ghost_family_resolves_to_custom_factory_path() {
        for id in [EffectId::Ghost, EffectId::Bat, EffectId::Bat2] {
            assert!(
                matches!(effect_spec(id), Some(EffectSpec::Custom)),
                "{id:?} should resolve to Custom, got {:?}",
                effect_spec(id)
            );
            assert_eq!(custom_duration_ms(id), 40000, "{id:?} duration");
            let built = super::super::factory::make_effect(
                id,
                super::super::spec::EffectAnchor::Point([0.0; 3]),
                None,
                None,
                None,
            );
            assert!(
                built.is_some_and(|e| !e.is_placeholder()),
                "{id:?} must have a real impl"
            );
        }
    }

    #[test]
    fn poisonhit_uses_org_argb_size_anim_speed_and_one_shot() {
        let Some(EffectSpec::Spr {
            sprite,
            duration_ms,
            size_scale,
            anim_speed,
            repeat,
            tint,
            pos_y,
            ..
        }) = effect_spec(EffectId::PoisonHit)
        else {
            panic!("Poisonhit should resolve to EffectSpec::Spr");
        };
        assert_eq!(sprite, "data/sprite/이팩트/poisonhit");
        assert_eq!(duration_ms, 500);
        assert_eq!(size_scale, 1.5);
        assert_eq!(anim_speed, 2.0);
        assert!(!repeat);
        assert_eq!(tint, [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(pos_y, 0.0);
    }

    #[test]
    fn darkbreath_tints_red_and_overrides_table_duration() {
        let Some(EffectSpec::Spr {
            sprite,
            duration_ms,
            size_scale,
            anim_speed,
            repeat,
            tint,
            pos_y,
            ..
        }) = effect_spec(EffectId::DarkBreath)
        else {
            panic!("Darkbreath should resolve to EffectSpec::Spr");
        };
        assert_eq!(sprite, "data/sprite/이팩트/darkbreath");
        assert_eq!(duration_ms, 1083);
        assert!((size_scale - 0.8).abs() < 1e-6);
        assert_eq!(anim_speed, 1.0);
        assert!(repeat);
        assert_eq!(tint, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(pos_y, -20.0);
    }

    #[test]
    fn bottom_songs_resolve_to_custom_not_missing_str() {
        for id in [
            EffectId::BottomDissonance,
            EffectId::BottomWhistle,
            EffectId::BottomServiceForYou,
            EffectId::BottomRokisweil,
            EffectId::BottomMag,
            EffectId::BottomGospel,
            EffectId::BottomSpider,
            EffectId::BottomFogWall,
            EffectId::BottomHermode,
            EffectId::BottomRunner,
            EffectId::BottomTransfer,
            EffectId::BottomEvilLand,
            EffectId::Dust,
            EffectId::TorchRed,
            EffectId::TorchGreen,
            EffectId::TorchPurple,
            EffectId::Glow1,
            EffectId::Glow2,
            EffectId::Glow11,
            EffectId::Glow12,
        ] {
            assert!(
                matches!(effect_spec(id), Some(EffectSpec::Custom)),
                "{id:?} must resolve to Custom, got {:?}",
                effect_spec(id)
            );
        }
    }

    #[test]
    fn batch7_procedural_effects_resolve_to_custom_not_missing_str() {
        for id in [
            EffectId::BlackDevil,
            EffectId::BlueCasting,
            EffectId::DarkCasting,
            EffectId::Electric,
            EffectId::Electric2,
            EffectId::HitLine,
            EffectId::HitLine2,
            EffectId::HitLine3,
            EffectId::HitLine4,
            EffectId::HitLine5,
            EffectId::HitLine6,
            EffectId::HitLine7,
            EffectId::GiantBody,
            EffectId::GiantBody2,
            EffectId::BabyBody,
            EffectId::BabyBody2,
            EffectId::BabyBodyBack,
            EffectId::JumpKick,
            EffectId::JumpBody,
            EffectId::LandBody,
            EffectId::SpinedBody,
            EffectId::SpinedBody2,
            EffectId::AsuraBody,
            EffectId::TaeReady,
            EffectId::Ef4WayBody,
        ] {
            assert!(
                matches!(effect_spec(id), Some(EffectSpec::Custom)),
                "{id:?} must resolve to Custom, got {:?}",
                effect_spec(id)
            );
        }
    }

    #[test]
    fn demonstration_loops_with_size_and_y_offset() {
        let Some(EffectSpec::Spr {
            sprite,
            size_scale,
            repeat,
            pos_y,
            ..
        }) = effect_spec(EffectId::Demonstration)
        else {
            panic!("Demonstration should resolve to EffectSpec::Spr");
        };
        assert_eq!(sprite, "data/sprite/이팩트/데몬스트레이션");
        assert!((size_scale - 1.2).abs() < 1e-6);
        assert!(repeat, "MT_LOOP means the action keeps cycling");
        assert_eq!(pos_y, -1.0);
    }

    /// `Effect_SPR` gives the whole family `RF_NODEPTHCHECK` and `m_animSpeed = 2`;
    /// the cases that reassign `m_renderFlag = RF_ALPHA` opt back into the depth
    /// test, and some set their own speed and vertical clearance.
    #[test]
    fn effect_spr_family_matches_its_reference_table() {
        for (id, pos, speed, no_depth) in [
            (EffectId::Tatami, -6.0, 6.0, false),
            (EffectId::Kaen, -1.0, 5.0, false),
            (EffectId::LightningS, -1.0, 2.0, false),
            (EffectId::Issen, -6.0, 2.0, true),
            (EffectId::Desperado, 0.0, 4.0, true),
            (EffectId::Tracking, 0.0, 2.0, true),
        ] {
            let Some(EffectSpec::Spr {
                pos_y,
                anim_speed,
                no_depth: spec_no_depth,
                ..
            }) = effect_spec(id)
            else {
                panic!("{id:?} should resolve to EffectSpec::Spr");
            };
            assert_eq!(pos_y, pos, "{id:?} pos_y");
            assert_eq!(anim_speed, speed, "{id:?} anim_speed");
            assert_eq!(spec_no_depth, no_depth, "{id:?} no_depth");
        }
    }

    /// The mat is drawn standing on its cell's west edge (clip x -45, about half a
    /// cell once scaled); the offset cancels that so it stands on the cell a skill
    /// unit actually occupies.
    #[test]
    fn tatami_mat_is_recentred_on_its_cell() {
        let Some(EffectSpec::Spr { clip_offset, .. }) = effect_spec(EffectId::Tatami) else {
            panic!("Tatami should resolve to EffectSpec::Spr");
        };
        let settled_mat_x = -45;
        assert_eq!(clip_offset, [-settled_mat_x, 0]);
    }

    #[test]
    fn dragonsmoke_resolves_to_custom_trail_effect() {
        let Some(EffectSpec::Custom) = effect_spec(EffectId::DragonSmoke) else {
            panic!("Dragonsmoke should resolve to EffectSpec::Custom");
        };
        let duration_ms = custom_duration_ms(EffectId::DragonSmoke);
        assert_eq!(
            duration_ms,
            u32::MAX,
            "ambient loop, persists for the map's lifetime"
        );
    }

    #[test]
    fn batch2_billboards_route_to_spr_burst_variants() {
        let Some(EffectSpec::Custom) = effect_spec(EffectId::ThunderStorm2) else {
            panic!("Thunderstorm2 should resolve to EffectSpec::Custom");
        };
        assert_eq!(
            custom_duration_ms(EffectId::ThunderStorm2),
            thunderstorm2::TOTAL_DURATION_MS
        );

        let Some(EffectSpec::SprBurst { sprite, burst, .. }) = effect_spec(EffectId::SlowPoison)
        else {
            panic!("Slowpoison should resolve to EffectSpec::SprBurst");
        };
        assert_eq!(sprite, "data/sprite/이팩트/particle3");
        assert_eq!(burst.period_frames, Some(5));
        assert_eq!(burst.pos_y_start, -20.0);
        assert!(
            burst.speed_range.1 < 0.0,
            "speed range stays negative for downward drift"
        );

        let Some(EffectSpec::SprBurst {
            burst,
            body_recolor,
            ..
        }) = effect_spec(EffectId::Edp)
        else {
            panic!("Edp should resolve to EffectSpec::SprBurst");
        };
        assert_eq!(burst.period_frames, Some(3));
        assert!((burst.size - 0.3).abs() < 1e-6);
        assert_eq!(
            body_recolor,
            Some(SprBodyRecolor {
                window_frames: (0, 80),
                rgb: [255, 0, 255]
            }),
            "Enchant Deadly Poison flickers the caster magenta",
        );
        let Some(EffectSpec::SprBurst {
            body_recolor: none, ..
        }) = effect_spec(EffectId::SlowPoison)
        else {
            unreachable!();
        };
        assert_eq!(none, None);
    }

    #[test]
    fn stormgust_resolves_to_factory_custom_with_str_overlay() {
        assert!(matches!(
            effect_spec(EffectId::StormGust),
            Some(EffectSpec::Custom)
        ));
    }

    #[test]
    fn warp_routes_to_factory_via_custom() {
        assert!(matches!(
            effect_spec(EffectId::Warp),
            Some(EffectSpec::Custom)
        ));
    }

    #[test]
    fn ez2str_family_specs() {
        assert!(matches!(
            effect_spec(EffectId::AuraBlade),
            Some(EffectSpec::Custom)
        ));
        for id in [EffectId::SoulBurn, EffectId::SoulChange] {
            assert!(
                matches!(effect_spec(id), Some(EffectSpec::Str { .. })),
                "{id:?} must resolve to a Str",
            );
        }
    }

    #[test]
    fn batch_fr_routes_to_custom() {
        for id in [
            EffectId::Cone,
            EffectId::Bottom,
            EffectId::Bottom2,
            EffectId::HeavensDrive,
            EffectId::FlowerCast,
        ] {
            assert!(
                matches!(effect_spec(id), Some(EffectSpec::Custom)),
                "{id:?} should be Custom",
            );
        }
    }

    #[test]
    fn dragonfear_keeps_its_str_and_gains_a_camera_shake() {
        assert!(matches!(
            effect_spec(EffectId::DragonFear),
            Some(EffectSpec::Str { .. })
        ));
        assert!(spawn_camera_shake(EffectId::DragonFear).is_some());
        assert!(spawn_camera_shake(EffectId::Hit1).is_none());
        // Champion impacts that quake the camera: Asura's target burst,
        // Explosion Spirits / Steel Body activation ring, Combo Finish,
        // Palm Strike, Tiger Fist.
        for id in [
            EffectId::TeiHit1x,
            EffectId::GumGang2,
            EffectId::HitLine,
            EffectId::HitLine2,
            EffectId::Bash3d2,
        ] {
            assert!(spawn_camera_shake(id).is_some(), "{id:?} must quake");
        }
    }
}
