use models::enums::class::JobName;
use models::enums::effect_id::EffectId;
use models::enums::skill_enums::SkillEnum;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CasterSkillEffects {
    pub cast: &'static [EffectId],
}

/// What a landed hit puts on the target. The original game launches two markers
/// independently — the attack's own spark and the skill table's marker — so a
/// skill with a marker of its own still shows the spark underneath it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitEffects {
    pub generic: &'static [EffectId],
    pub skill: &'static [EffectId],
    /// Sonic Blow and Chain Combo turn the target a quarter turn on the spot
    /// rather than drawing their table marker.
    pub spins_target: bool,
}

impl HitEffects {
    pub fn iter(&self) -> impl Iterator<Item = EffectId> {
        let (generic, skill) = (self.generic, self.skill);
        generic.iter().chain(skill).copied()
    }

    pub fn is_empty(&self) -> bool {
        self.generic.is_empty() && self.skill.is_empty()
    }
}

/// Everything decided at or before cast start: the begin-cast visual and
/// whether the cast bar / begin aura are suppressed. Distinct from
/// [`CasterSkillEffects`], which is the execution-time (cast-END) visual.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CastingSkill {
    pub begin: &'static [EffectId],
    pub hide_cast_bar: bool,
    pub hide_cast_aura: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TargetSkillEffects {
    pub on_target: &'static [EffectId],
    pub before_hit: &'static [EffectId],
    pub hit: &'static [EffectId],
    pub hit_extra_delay_secs: f32,
}

impl CasterSkillEffects {
    const fn cast(cast: &'static [EffectId]) -> Self {
        Self { cast }
    }
}

impl TargetSkillEffects {
    const fn on_target(on_target: &'static [EffectId]) -> Self {
        Self {
            on_target,
            before_hit: &[],
            hit: &[],
            hit_extra_delay_secs: 0.0,
        }
    }
    const fn hit(hit: &'static [EffectId]) -> Self {
        Self {
            on_target: &[],
            before_hit: &[],
            hit,
            hit_extra_delay_secs: 0.0,
        }
    }
}

/// Mercenary skills reuse the visuals and sounds of the base class skill they
/// mirror. Callers of the effect/sound tables resolve a merc skill to its base
/// first; skills with no mapping (including support buffs that have no dedicated
/// effect in the original game) pass through unchanged.
pub fn merc_skill_base(skill: SkillEnum) -> SkillEnum {
    use SkillEnum as S;
    match skill {
        S::MsBash => S::SmBash,
        S::MsMagnum => S::SmMagnum,
        S::MsBowlingbash => S::KnBowlingbash,
        S::MsParrying => S::LkParrying,
        S::MsReflectshield => S::CrReflectshield,
        S::MsBerserk => S::LkBerserk,
        S::MaDouble => S::AcDouble,
        S::MaShower => S::AcShower,
        S::MaSharpshooting => S::SnSharpshooting,
        S::MaChargearrow => S::AcChargearrow,
        S::MaSkidtrap => S::HtSkidtrap,
        S::MaLandmine => S::HtLandmine,
        S::MaSandman => S::HtSandman,
        S::MaFreezingtrap => S::HtFreezingtrap,
        S::MaRemovetrap => S::HtRemovetrap,
        S::MlPierce => S::KnPierce,
        S::MlBrandish => S::KnBrandishspear,
        S::MlSpiralpierce => S::LkSpiralpierce,
        S::MlDefender => S::CrDefender,
        S::MlAutoguard => S::CrAutoguard,
        S::MlDevotion => S::CrDevotion,
        S::MerMagnificat => S::PrMagnificat,
        S::MerProvoke => S::SmProvoke,
        S::MerSight => S::MgSight,
        S::MerDecagi => S::AlDecagi,
        S::MerIncagi => S::AlIncagi,
        S::MerBlessing => S::AlBlessing,
        S::MerKyrie => S::PrKyrie,
        S::MerLexdivina => S::PrLexdivina,
        other => other,
    }
}

pub fn is_ground_cast(skill: SkillEnum) -> bool {
    let skill = merc_skill_base(skill);
    use SkillEnum as S;
    matches!(
        skill,
        S::MgSafetywall
            | S::MgFirewall
            | S::MgThunderstorm
            | S::AlPneuma
            | S::AlWarp
            | S::AcShower
            | S::PrBenedictio
            | S::PrSanctuary
            | S::PrMagnus
            | S::WzFirepillar
            | S::WzMeteor
            | S::WzVermilion
            | S::WzIcewall
            | S::WzStormgust
            | S::WzHeavendrive
            | S::WzQuagmire
            | S::BsHammerfall
            | S::HtSkidtrap
            | S::HtLandmine
            | S::HtAnklesnare
            | S::HtShockwave
            | S::HtSandman
            | S::HtFlasher
            | S::HtFreezingtrap
            | S::HtBlastmine
            | S::HtClaymoretrap
            | S::HtTalkiebox
            | S::AsVenomdust
            | S::RgGraffiti
            | S::AmDemonstration
            | S::AmCannibalize
            | S::AmSpheremine
            | S::MoBodyrelocation
            | S::SaVolcano
            | S::SaDeluge
            | S::SaViolentgale
            | S::SaLandprotector
            | S::WsSystemcreate
            | S::PfFogwall
            | S::CrSlimpitcher
            | S::HwGanbantein
            | S::HwGravitation
            | S::CrCultivation
            | S::GsGrounddrift
            | S::NjShadowjump
            | S::NjSuiton
    )
}

pub fn caster_cast_on_use(skill: SkillEnum) -> bool {
    let skill = merc_skill_base(skill);
    use SkillEnum as S;
    matches!(
        skill,
        S::AscMeteorassault | S::SmMagnum | S::WzSightrasher | S::RgRaid
    )
}

/// Heal-family skills that become an attack on undead. When the damage packet
/// lands with a non-zero amount their no-damage visuals are dropped, leaving only
/// the hit spark: the revive glyph must not play on something that was never
/// revived.
pub fn suppresses_visuals_on_damage(skill: SkillEnum, damage: i32) -> bool {
    damage != 0 && merc_skill_base(skill) == SkillEnum::AllResurrection
}

pub fn ground_placed_effect(skill: SkillEnum, level: i16) -> &'static [EffectId] {
    let skill = merc_skill_base(skill);
    use EffectId as E;
    use SkillEnum as S;
    match skill {
        S::WzStormgust => &[E::StormGust],
        S::WzMeteor => &[E::MeteorStorm],
        S::WzVermilion => &[E::Lord],
        S::WzHeavendrive => &[E::HeavensDrive],
        S::MgThunderstorm => &[E::ThunderStorm],
        S::BsHammerfall => &[E::CrashEarth],
        S::HwGanbantein => &[E::Ganbantein],
        S::HtDetecting => &[E::Detecting],
        S::PrBenedictio => &[E::Benedictio],
        S::AlPneuma => &[E::Pneuma],
        S::CrSlimpitcher if level < 6 => &[E::Slim],
        S::CrSlimpitcher if level < 10 => &[E::Slim2],
        S::CrSlimpitcher => &[E::Slim3],
        S::CrCultivation => &[E::BeginSpell6],
        _ => &[],
    }
}

/// Potion index for a pitcher throw (see `throw_item::potion_throw_params`),
/// or `None` for skills that don't throw a potion. Potion Pitcher's five levels
/// map to red/orange/yellow/white/blue; Slim Potion Pitcher's tiers to
/// red/yellow/white slim potions.
pub fn potion_throw_index(skill: SkillEnum, level: i16) -> Option<u8> {
    use SkillEnum as S;
    Some(match skill {
        S::AmPotionpitcher => level.clamp(1, 5) as u8,
        S::CrSlimpitcher if level < 6 => 6,
        S::CrSlimpitcher if level < 10 => 7,
        S::CrSlimpitcher => 8,
        _ => return None,
    })
}

pub fn begin_cast_effect(skill: SkillEnum) -> &'static [EffectId] {
    let skill = merc_skill_base(skill);
    use EffectId as E;
    use SkillEnum as S;
    match skill {
        S::HtPhantasmic
        | S::AmSpheremine
        | S::HwMagicpower
        | S::HtBlitzbeat
        | S::BaMusicalstrike
        | S::DcThrowarrow
        | S::SnFalconassault
        | S::AmDemonstration
        | S::RgStripweapon
        | S::RgStripshield
        | S::RgStriparmor
        | S::RgStriphelm => &[E::Bash],

        S::StChasewalk => &[E::CastSpin],

        S::MgNapalmbeat
        | S::MgSoulstrike
        | S::NpcDarkstrike
        | S::NpcStop
        | S::NpcWidesight
        | S::MgColdbolt
        | S::MgFrostdiver
        | S::MgStonecurse
        | S::MgFireball
        | S::MgFirewall
        | S::MgFirebolt
        | S::MgLightningbolt
        | S::MgThunderstorm
        | S::MgSafetywall
        | S::MgSrecovery
        | S::MgSight
        | S::MgEnergycoat
        | S::WzFirepillar
        | S::WzSightrasher
        | S::WzMeteor
        | S::WzJupitel
        | S::NpcDarkthunder
        | S::WzVermilion
        | S::WzIcewall
        | S::WzSightblaster
        | S::WzFrostnova
        | S::WzStormgust
        | S::WzEarthspike
        | S::WzHeavendrive
        | S::WzQuagmire
        | S::WzWaterball
        | S::MerMagnificat
        | S::PrImpositio
        | S::PrSuffragium
        | S::PrAspersio
        | S::PrBenedictio
        | S::PrSanctuary
        | S::PrStrecovery
        | S::PrKyrie
        | S::PrMagnificat
        | S::PrGloria
        | S::PrLexdivina
        | S::PrTurnundead
        | S::PrLexaeterna
        | S::PrMagnus
        | S::AlHeal
        | S::AlBlessing
        | S::CashBlessing
        | S::AlIncagi
        | S::CashIncagi
        | S::AlPneuma
        | S::AlRuwach
        | S::AlHolywater
        | S::AlCrucis
        | S::AlAngelus
        | S::AlCure
        | S::AlHolylight
        | S::AllResurrection
        | S::BsRepairweapon
        | S::CrGrandcross
        | S::CrProvidence
        | S::CrDevotion
        | S::CrFullprotection
        | S::MoSteelbody
        | S::MoCallspirits
        | S::MoAbsorbspirits
        | S::MoFingeroffensive
        | S::MoInvestigate
        | S::AmPotionpitcher
        | S::AmAcidterror
        | S::AmCannibalize
        | S::CrSlimpitcher
        | S::CrAciddemonstration
        | S::HwMagiccrasher
        | S::HwNapalmvulcan
        | S::PfHpconversion
        | S::PfSoulchange
        | S::PfMemorize
        | S::AlDecagi
        | S::AlWarp
        | S::HwGravitation
        | S::ChSoulcollect
        | S::MoKitranslation
        | S::SaAutospell
        | S::PfDoublecasting
        | S::SaFlamelauncher
        | S::SaFrostweapon
        | S::SaLightningloader
        | S::SaSeismicweapon
        | S::SaVolcano
        | S::SaDeluge
        | S::SaViolentgale
        | S::SaLandprotector
        | S::AmCpWeapon
        | S::AmCpShield
        | S::AmCpArmor
        | S::AmCpHelm
        | S::SaSpellbreaker
        | S::SaDispell => &[E::BeginSpell],

        S::SaElementwater | S::NjHyousensou | S::NjHyousyouraku | S::NjSuiton => &[E::BeginSpell2],
        S::SaElementfire | S::NjKouenka | S::NjBakuenryu | S::NjKaensin => &[E::BeginSpell3],
        S::SaElementground => &[E::BeginSpell4],
        S::SaElementwind | S::NjHuujin | S::NjKamaitachi | S::NjRaigekisai => &[E::BeginSpell5],

        S::PaPressure
        | S::HpAssumptio
        | S::HpBasilica
        | S::SnSharpshooting
        | S::CgArrowvulcan
        | S::SnWindwalk
        | S::PaShieldchain
        | S::CgTarotcard
        | S::KnChargeatk
        | S::PrRedemptio
        | S::HwGanbantein
        | S::BaPangvoice => &[E::BeginSpell6],

        S::AsSplasher | S::StPreserve | S::AscBreaker | S::AscMeteorassault => &[E::BeginSpell7],

        S::AlDemonbane => &[E::BeginSpellWhite],
        S::AcConcentration => &[E::IncAgiDex],
        S::MoExtremityfist => &[E::BeginAsura],

        S::AmCallhomun
        | S::AmRest
        | S::AmResurrecthomun
        | S::WeMale
        | S::WeBaby
        | S::WeCallparent
        | S::WeCallbaby => &[E::CoupleCasting],
        S::WeFemale => &[E::HeartCasting],

        S::AmTwilight1 => &[E::Twilight1],
        S::AmTwilight2 => &[E::Twilight2],
        S::AmTwilight3 => &[E::Twilight3],

        S::LkSpiralpierce => &[E::PierceBody],

        S::TkHighjump => &[E::JumpBody, E::Peong],

        S::TkRun
        | S::SgFeel
        | S::SgHate
        | S::SgFusion
        | S::TkSevenwind
        | S::TkMission
        | S::SlStin
        | S::SlStun
        | S::SlSma
        | S::SlKaahi
        | S::SlKaupe
        | S::SlKaite
        | S::SlKaizel
        | S::GsBullseye
        | S::GsTracking
        | S::GsPiercingshot
        | S::GsDust
        | S::GsMadnesscancel
        | S::GsAdjustment
        | S::GsGrounddrift
        | S::NjHuuma
        | S::NjBunsinjyutsu
        | S::NjNen
        | S::SlSwoo
        | S::SlSke
        | S::SlSka
        | S::SlAlchemist
        | S::SlMonk
        | S::SlStar
        | S::SlSage
        | S::SlCrusader
        | S::SlSupernovice
        | S::SlKnight
        | S::SlWizard
        | S::SlPriest
        | S::SlBarddancer
        | S::SlRogue
        | S::SlAssasin
        | S::SlBlacksmith
        | S::SlHunter
        | S::SlSoullinker
        | S::SlHigh => &[E::BlueCasting],

        S::NpcUndeadattack => &[E::DarkCasting],

        _ => &[],
    }
}

pub fn fire_glyph_effect(skill: SkillEnum) -> &'static [EffectId] {
    let skill = merc_skill_base(skill);
    use EffectId as E;
    use SkillEnum as S;
    match skill {
        S::KnBrandishspear => &[E::Brandish2],
        S::AcChargearrow
        | S::SmBash
        | S::AcDouble
        | S::McMammonite
        | S::HtPower
        | S::TfPoison
        | S::HtLandmine
        | S::HtFreezingtrap
        | S::HtBlastmine
        | S::HtClaymoretrap
        | S::NpcSmoking
        | S::NpcBlooddrain
        | S::NpcEnergydrain
        | S::NpcDarkbreath
        | S::SaInstantdeath
        | S::SaComa => &[E::Bash],
        _ => &[],
    }
}

pub fn casting_skill(skill: SkillEnum) -> CastingSkill {
    let skill = merc_skill_base(skill);
    use SkillEnum as S;
    CastingSkill {
        begin: begin_cast_effect(skill),
        hide_cast_bar: matches!(
            skill,
            S::KnBowlingbash | S::KnBrandishspear | S::LkSpiralpierce | S::TkHighjump
        ),
        hide_cast_aura: matches!(
            skill,
            S::KnBowlingbash | S::KnBrandishspear | S::LkSpiralpierce
        ),
    }
}

pub fn is_cast_circle(id: EffectId) -> bool {
    use EffectId as E;
    matches!(
        id,
        E::BeginSpell
            | E::BeginSpell2
            | E::BeginSpell3
            | E::BeginSpell4
            | E::BeginSpell5
            | E::BeginSpell6
            | E::BeginSpell7
            | E::BeginSpellWhite
            | E::BlueCasting
            | E::BeginAsura
            | E::CoupleCasting
            | E::HeartCasting
            | E::CastSpin
            | E::IncAgiDex
            | E::Brandish2
    )
}

pub fn beginspell_for_element(property: u32) -> EffectId {
    match property {
        1 => EffectId::BeginSpell2,
        3 => EffectId::BeginSpell3,
        2 => EffectId::BeginSpell4,
        4 => EffectId::BeginSpell5,
        6 => EffectId::BeginSpell6,
        5 => EffectId::BeginSpell7,
        _ => EffectId::BeginSpell,
    }
}

pub fn sevenwind_aura(level: i16) -> EffectId {
    const AURAS: [EffectId; 7] = [
        EffectId::BeginAsura1,
        EffectId::BeginAsura2,
        EffectId::BeginAsura3,
        EffectId::BeginAsura4,
        EffectId::BeginAsura5,
        EffectId::BeginAsura6,
        EffectId::BeginAsura7,
    ];
    AURAS[(level.clamp(1, 7) - 1) as usize]
}

pub fn caster_skill_effects(skill: SkillEnum) -> CasterSkillEffects {
    let skill = merc_skill_base(skill);
    use EffectId as E;
    use SkillEnum as S;
    type C = CasterSkillEffects;

    match skill {
        S::SmMagnum => C::cast(&[E::MagnumBreak]),
        S::AlHolywater => C::cast(&[E::Aqua]),
        S::AlCrucis => C::cast(&[E::Signum]),
        S::AlAngelus => C::cast(&[E::Angelus]),
        S::AcConcentration => C::cast(&[E::Concentration]),
        S::NvFirstaid => C::cast(&[E::FirstAid]),
        S::WeCallpartner => C::cast(&[E::CoupleCasting]),

        S::KnPierce => C::cast(&[E::PierceSelf]),
        S::KnSpearstab => C::cast(&[E::SpearStabSelf]),
        S::KnSpearboomerang => C::cast(&[E::SpearBmrSelf]),
        S::KnBowlingbash => C::cast(&[E::BowlingSelf]),
        S::KnBrandishspear => C::cast(&[]),
        S::SmEndure => C::cast(&[E::Endure]),
        S::KnTwohandquicken | S::KnOnehand => C::cast(&[E::TwoHandQuicken]),
        S::PrMagnificat | S::MerMagnificat => C::cast(&[E::Magnificat]),
        S::PrGloria => C::cast(&[E::Gloria]),
        S::PrKyrie => C::cast(&[E::Kyrie]),
        S::PrTurnundead => C::cast(&[E::TurnUndead]),
        S::WzFirepillar => C::cast(&[E::FirePillar]),
        S::WzSightrasher => C::cast(&[E::SightRasher]),
        S::WzStormgust => C::cast(&[E::StormGust]),
        S::HtSpringtrap => C::cast(&[E::SpringTrap]),
        S::HtRemovetrap => C::cast(&[E::RemoveTrap]),
        S::AsSonicblow => C::cast(&[E::SonicBlow2]),

        S::MoAbsorbspirits => C::cast(&[E::AbsorbSpirits]),
        S::MoExplosionspirits => C::cast(&[E::GumGang, E::GumGang2]),
        S::MoSteelbody => C::cast(&[E::SteelBody, E::GumGang2]),
        S::MoChaincombo => C::cast(&[E::GumGang3]),
        S::MoCombofinish => C::cast(&[E::GumGang3, E::HitLine]),
        S::ChTigerfist => C::cast(&[E::Bash3d2, E::GumGang3]),
        S::ChChaincrush => C::cast(&[E::GumGang3]),

        S::CrGrandcross => C::cast(&[E::GrandCross]),
        S::CrDevotion => C::cast(&[E::Devotion]),
        S::CrSpearquicken => C::cast(&[E::SpearQuicken]),
        S::CrReflectshield => C::cast(&[E::ReflectShield]),
        S::CrDefender => C::cast(&[E::Defender]),
        S::CrShrink => C::cast(&[E::Shrink]),
        S::CrAutoguard => C::cast(&[E::Guard]),
        S::PaSacrifice => C::cast(&[E::Bash3d]),
        S::LkSpiralpierce => C::cast(&[]),
        S::LkParrying => C::cast(&[E::Guard]),
        S::LkHeadcrush => C::cast(&[E::Bash3d3]),
        S::LkJointbeat => C::cast(&[E::Bash3d4]),
        S::LkAurablade => C::cast(&[E::AuraBlade, E::AuraBlade2]),
        S::LkBerserk | S::LkFury | S::MsBerserk => C::cast(&[E::RedBody]),

        S::MgEnergycoat => C::cast(&[E::EnergyCoat]),
        S::BsAdrenaline | S::BsAdrenaline2 => C::cast(&[E::HasteUp]),
        S::BsMaximize => C::cast(&[E::MaxPower]),
        S::BsOverthrust | S::WsOverthrustmax => C::cast(&[E::OverThrust]),
        S::McLoud => C::cast(&[E::Loud]),
        S::WsMeltdown => C::cast(&[E::Meltdown]),
        S::WsCartboost => C::cast(&[E::CartBoost]),

        S::SgSunComfort | S::SgMoonComfort | S::SgStarComfort => {
            C::cast(&[E::FlowerCast, E::Hated])
        }
        S::TkSevenwind => C::cast(&[E::StormKick3, E::BeginAsura1]),

        S::RgIntimidate => C::cast(&[E::Intimidate]),
        S::RgRaid => C::cast(&[E::TeiHit3]),
        S::StPreserve => C::cast(&[E::Guard2]),
        S::StRejectsword => C::cast(&[E::RejectSword]),

        S::SnSight => C::cast(&[E::TrueSight]),
        S::SnWindwalk => C::cast(&[E::Portal4]),
        S::CgLongingfreedom => C::cast(&[E::ChemicalBody]),
        S::CgMoonlit => C::cast(&[E::SphereWind2]),
        S::CgMarionette => C::cast(&[E::LineLink3, E::PinkBody]),
        S::BaFrostjoker => C::cast(&[E::TalkFrostJoke]),
        S::BaPangvoice => C::cast(&[E::Fvoice]),
        S::DcScream => C::cast(&[E::TalkScream]),
        S::DcWinkcharm => C::cast(&[E::Wink]),

        S::SaMagicrod => C::cast(&[E::MagicRod]),
        S::HwSouldrain => C::cast(&[E::EnergyDrain2]),
        S::PfHpconversion => C::cast(&[E::EnergyDrain3]),
        S::PfSoulchange => C::cast(&[E::LineLink2, E::LinkLight, E::SoulChange]),
        S::PfMemorize => C::cast(&[E::Memorize]),

        S::AscMeteorassault => C::cast(&[E::SoulBreaker2]),
        S::AscEdp => C::cast(&[E::Edp]),
        S::AmPotionpitcher => C::cast(&[E::ThrowItem2]),
        S::AmBerserkpitcher => C::cast(&[E::ThrowItem5]),
        S::ItmTomahawk => C::cast(&[E::ShieldBoomerang2]),

        S::TkReadystorm | S::TkReadydown | S::TkReadyturn | S::TkReadycounter | S::TkDodge => {
            C::cast(&[E::TaeReady])
        }
        S::TkStormkick => C::cast(&[E::StormKick]),
        S::TkCounter => C::cast(&[E::HitLine5]),
        S::TkJumpkick => C::cast(&[E::JumpKick]),
        S::TkHighjump => C::cast(&[E::LandBody]),
        S::TkRun => C::cast(&[E::Run]),

        S::GsMadnesscancel => C::cast(&[E::MadnessBlue]),
        S::GsAdjustment | S::GsGatlingfever => C::cast(&[E::MadnessRed]),
        S::GsIncreasing => C::cast(&[E::AgiUp]),
        S::GsDesperado => C::cast(&[E::Desperado]),
        S::NjRaigekisai => C::cast(&[E::ThunderStorm2]),
        S::NjHyousyouraku => C::cast(&[E::Hyousyouraku]),

        S::HfliSpeed | S::HfliFleet => C::cast(&[E::HomunCasting]),
        S::HlifChange => C::cast(&[E::Memorize]),
        S::HvanExplosion => C::cast(&[E::SuiExplosion]),
        S::HamiDefence => C::cast(&[E::HamiDefence]),
        S::HamiCastle => C::cast(&[E::HamiCastle]),
        S::HamiBloodlust => C::cast(&[E::HamiBlood]),
        S::HlifAvoid => C::cast(&[E::AgiUp]),

        S::NpcChangewater => C::cast(&[E::ChangeCold]),
        S::NpcChangeground => C::cast(&[E::ChangeEarth]),
        S::NpcChangefire => C::cast(&[E::ChangeFire]),
        S::NpcChangewind => C::cast(&[E::ChangeWind]),
        S::NpcChangepoison => C::cast(&[E::ChangePoison]),
        S::NpcChangeholy => C::cast(&[E::Chaingeholy]),
        S::NpcChangedarkness => C::cast(&[E::ChangeDark]),
        S::NpcChangetelekinesis => C::cast(&[E::ChangeFlame]),
        S::NpcSelfdestruction => C::cast(&[E::SuiExplosion]),
        S::NpcSummonslave => C::cast(&[E::SummonSlave]),
        S::NpcKeeping => C::cast(&[E::Keeping]),
        S::NpcDefender => C::cast(&[E::Deffender]),
        S::NpcPowerup => C::cast(&[E::GumGangNpc]),
        S::NpcAgiup => C::cast(&[E::AgiUp]),
        S::NpcSuicide => C::cast(&[E::Suicide]),
        S::NpcStoneskin => C::cast(&[E::Keeping]),
        S::NpcAntimagic => C::cast(&[E::Guard3]),
        S::NpcWidesight => C::cast(&[E::Sight]),
        S::NpcWideconfuse => C::cast(&[E::WideConfuse]),
        S::NpcDragonfear => C::cast(&[E::DragonFear]),
        S::NpcWidebleeding => C::cast(&[E::Bleeding]),
        S::NpcPulsestrike => C::cast(&[E::SoulBreaker2]),
        S::NpcGranddarkness => C::cast(&[E::GrandCross2]),
        S::NpcEarthquake => C::cast(&[E::NpcEarthquake]),

        _ => C::default(),
    }
}

pub fn target_skill_effects(skill: SkillEnum) -> TargetSkillEffects {
    let skill = merc_skill_base(skill);
    use EffectId as E;
    use SkillEnum as S;
    type T = TargetSkillEffects;

    match skill {
        // Self-AoE caster fx (fired at the use packet) charge up before impact;
        // hold the hit so the damage lands when the effect hits, not on the
        // backdated server tick that would otherwise precede the visual.
        S::SmMagnum => T {
            hit_extra_delay_secs: 8.0 / 60.0,
            ..Default::default()
        },
        S::AscMeteorassault => T {
            hit_extra_delay_secs: 28.0 / 60.0,
            ..Default::default()
        },
        S::RgRaid => T {
            hit_extra_delay_secs: 20.0 / 60.0,
            ..Default::default()
        },
        S::SmBash => T::hit(&[E::Hit2]),
        S::SmProvoke => T {
            on_target: &[E::Provoke],
            hit: &[E::Hit2],
            ..Default::default()
        },
        S::MgNapalmbeat => T::hit(&[E::Hit2]),
        S::MgSoulstrike => T {
            before_hit: &[E::SoulStrike],
            hit: &[E::Hit2],
            ..Default::default()
        },
        S::MgFirebolt => T::on_target(&[E::FireArrow]),
        S::MgFireball => T {
            on_target: &[E::FireBall],
            hit: &[E::Hit2],
            ..Default::default()
        },
        S::MgColdbolt => T::on_target(&[E::IceArrow]),
        S::MgLightningbolt => T::on_target(&[E::LightBolt]),
        S::MgFrostdiver => T {
            before_hit: &[E::FrostDiver],
            hit: &[E::FrostDiver2],
            ..Default::default()
        },
        S::MgStonecurse => T {
            on_target: &[E::StoneCurse],
            hit: &[E::StoneCurse],
            ..Default::default()
        },
        S::MgThunderstorm => T::on_target(&[E::ThunderStorm]),
        S::AlDemonbane => T::on_target(&[E::Tanji2]),
        S::AlHeal => T::on_target(&[E::Heal]),
        S::AlHolylight => T::hit(&[E::HolyHit]),
        S::AlCure => T::on_target(&[E::Cure]),
        S::AlIncagi | S::CashIncagi => T::on_target(&[E::IncAgility]),
        S::AlDecagi => T {
            on_target: &[E::DecAgility],
            hit: &[E::Hit2],
            ..Default::default()
        },
        S::AlBlessing | S::CashBlessing => T::on_target(&[E::Blessing]),
        S::AcDouble | S::AcShower | S::HtPower => T::hit(&[E::Hit2]),
        S::McMammonite => T::hit(&[E::Coin]),
        S::McCartrevolution => T::hit(&[E::CartRevolution]),
        S::TfSteal => T {
            on_target: &[E::Steal],
            hit: &[E::Hit2],
            ..Default::default()
        },
        S::TfPoison => T::hit(&[E::Hit2]),
        S::TfDetoxify => T::on_target(&[E::Detoxication]),
        S::TfSprinklesand => T::on_target(&[E::SprinkleSand]),
        S::TfThrowstone => T::on_target(&[E::ThrowItem3]),

        S::KnPierce | S::KnSpearstab => T::hit(&[E::Pierce]),
        S::KnSpearboomerang => T {
            on_target: &[E::SpearBmr],
            hit: &[E::Hit4],
            ..Default::default()
        },
        S::KnBowlingbash => T::hit(&[E::BowlingBash]),
        S::KnBrandishspear => T::on_target(&[E::BrandishSpear]),
        S::PrImpositio => T {
            on_target: &[E::Impositio],
            hit: &[E::Impositio],
            ..Default::default()
        },
        S::PrSuffragium => T {
            on_target: &[E::Suffragium],
            hit: &[E::Suffragium],
            ..Default::default()
        },
        S::PrAspersio => T {
            on_target: &[E::Aspersio],
            hit: &[E::HolyHit],
            ..Default::default()
        },
        S::PrTurnundead => T {
            hit: &[E::HolyHit],
            hit_extra_delay_secs: 50.0 / 60.0,
            ..Default::default()
        },
        S::PrMagnus => T::hit(&[E::HolyHit]),
        S::PrMagnificat | S::MerMagnificat => T::hit(&[E::Magnificat]),
        S::PrGloria => T::hit(&[E::Gloria]),
        S::PrLexdivina => T {
            on_target: &[E::LexDivina],
            hit: &[E::LexDivina],
            ..Default::default()
        },
        S::PrLexaeterna => T {
            on_target: &[E::LexAeterna],
            hit: &[E::LexAeterna],
            ..Default::default()
        },
        S::PrSlowpoison => T::on_target(&[E::SlowPoison]),
        S::PrStrecovery => T::on_target(&[E::Recovery]),
        S::HpAssumptio | S::CashAssumptio => T::on_target(&[E::Assumptio, E::Assumptio2]),
        S::WzFirepillar => T::hit(&[E::FireHit]),
        S::WzSightrasher => T {
            hit: &[E::FireHit],
            hit_extra_delay_secs: 10.0 / 60.0,
            ..Default::default()
        },
        S::WzJupitel => T {
            on_target: &[E::Yufitel],
            hit: &[E::Yufitelhit],
            ..Default::default()
        },
        S::WzStormgust => T::hit(&[E::ColdHit]),
        S::WzMeteor => T::hit(&[E::FireHit]),
        S::WzVermilion => T::hit(&[E::WindHit]),
        S::WzFrostnova => T {
            on_target: &[E::FrostDiver2],
            hit: &[E::FrostDiver2],
            ..Default::default()
        },
        S::WzEarthspike => T::on_target(&[E::EarthSpike]),
        S::WzHeavendrive => T::default(),
        S::WzQuagmire => T::hit(&[E::EarthHit]),
        S::WzWaterball => T::on_target(&[E::WaterBall2]),
        S::WzEstimation => T::hit(&[E::LockOn]),
        S::BsRepairweapon => T::on_target(&[E::RepairWeapon]),
        S::BsWeaponperfect => T::on_target(&[E::Perfection]),
        S::HtSkidtrap => T::hit(&[E::BowlingBash]),
        S::HtBlitzbeat => T::hit(&[E::BlitzBeat]),
        S::AsSonicblow => T {
            on_target: &[E::SonicBlow],
            hit: &[E::SonicBlowHit],
            ..Default::default()
        },
        S::AsGrimtooth => T {
            on_target: &[E::Grimtooth],
            hit: &[E::GrimtoothAtk],
            ..Default::default()
        },
        S::AsVenomdust => T::hit(&[E::VenomDust]),
        S::AsEnchantpoison => T::on_target(&[E::EnchantPoisonFlow]),
        S::AsPoisonreact => T::on_target(&[E::PoisonReact]),
        S::AsSplasher => T::on_target(&[E::EnchantPoison, E::Splasher]),
        S::AsVenomknife => T::on_target(&[E::ThrowItem6]),
        S::AscBreaker => T::on_target(&[E::SoulBreaker]),

        S::MoChaincombo => T {
            on_target: &[E::TeiHit1, E::ChainCombo],
            hit: &[E::SonicBlowHit],
            ..Default::default()
        },
        S::MoBalkyoung => T::hit(&[E::Hit3]),
        S::MoCombofinish | S::ChTigerfist => T::hit(&[E::Hit2]),
        S::MoExtremityfist => T::on_target(&[E::TeiHit1x]),
        S::MoTripleattack => T::on_target(&[E::TripleAttack]),
        S::MoInvestigate => T::on_target(&[E::TeiHit2, E::Chimto]),
        S::ChPalmstrike => T::on_target(&[E::HitLine2]),
        S::ChChaincrush => T {
            on_target: &[E::Chemical2],
            hit: &[E::Hit2],
            ..Default::default()
        },
        S::MoFingeroffensive => T {
            on_target: &[E::Tanji],
            hit: &[E::Hit2],
            ..Default::default()
        },

        S::CrHolycross => T::on_target(&[E::HolyCross]),
        S::CrShieldboomerang => T::on_target(&[E::ShieldBoomerang]),
        S::CrAciddemonstration => T::on_target(&[E::ThrowItem4, E::AcidDemon]),
        S::CrShieldcharge => T::on_target(&[E::ShieldCharge]),
        S::CrProvidence => T::on_target(&[E::Providence]),
        S::CrFullprotection => T::on_target(&[E::ChemicalProtection, E::ChemicalBody]),
        S::PaShieldchain => T::on_target(&[E::ShieldBoomerang3]),
        S::PaPressure => T {
            on_target: &[E::Pressure],
            hit: &[E::Hit2],
            ..Default::default()
        },
        S::PaSacrifice => T::hit(&[E::Hit2]),
        S::LkSpiralpierce => T {
            on_target: &[E::Magnum2],
            hit: &[E::Pierce],
            ..Default::default()
        },
        S::WsCarttermination => T::on_target(&[E::Cartter]),

        S::RgBackstap => T::on_target(&[E::BackStap]),
        S::RgStealcoin => T::on_target(&[E::RgCoin, E::StealCoin]),
        S::RgStripweapon => T::on_target(&[E::StripWeapon]),
        S::RgStripshield => T::on_target(&[E::StripShield]),
        S::RgStriparmor => T::on_target(&[E::StripArmor]),
        S::RgStriphelm => T::on_target(&[E::StripHelm]),
        S::RgCloseconfine => T::on_target(&[E::QuakeBody4]),
        S::StFullstrip => T::on_target(&[E::RgCoin2]),

        S::SnFalconassault => T {
            on_target: &[E::FalconAssault],
            hit: &[E::BlitzBeat],
            ..Default::default()
        },
        S::CgTarotcard => T::on_target(&[E::ChemicalBody]),
        S::SnSharpshooting => T {
            on_target: &[E::TripleAttack2],
            hit: &[E::Hit2],
            ..Default::default()
        },
        S::CgArrowvulcan => T {
            on_target: &[E::TripleAttack3],
            hit: &[E::Hit2],
            ..Default::default()
        },

        S::SaSpellbreaker => T::on_target(&[E::SpellBreaker]),
        S::SaDispell => T::on_target(&[E::Dispell]),
        S::SaFlamelauncher | S::SaElementfire => T::on_target(&[E::FlameLauncher]),
        S::SaFrostweapon | S::SaElementwater => T::on_target(&[E::FrostWeapon]),
        S::SaLightningloader | S::SaElementwind => T::on_target(&[E::LightningLoader]),
        S::SaSeismicweapon | S::SaElementground => T::on_target(&[E::SeismicWeapon]),
        S::HwMagiccrasher => T::on_target(&[E::MagicCrasher]),
        S::HwMagicpower => T::on_target(&[E::LightBlade]),
        S::HwNapalmvulcan => T::on_target(&[E::NapalmValcan]),
        S::HwSouldrain => T::on_target(&[E::TransBlueBody]),
        S::PfSoulchange => T::on_target(&[E::LinkLight, E::SoulChange]),
        S::PfDoublecasting => T::on_target(&[E::DoubleCastBody]),
        S::PfSoulburn => T::on_target(&[E::SoulBurn, E::MagicCrasher]),

        S::AmAcidterror => T::on_target(&[E::ThrowItem]),
        S::AmBerserkpitcher => T::on_target(&[E::PotionBerserk]),
        S::AmCpWeapon | S::AmCpShield | S::AmCpArmor | S::AmCpHelm => {
            T::on_target(&[E::ChemicalProtection])
        }

        S::TkDownkick => T::on_target(&[E::PressedBody, E::HitLine6]),
        S::TkTurnkick => T::on_target(&[E::SpinedBody2, E::HitLine4]),
        S::TkCounter => T::on_target(&[E::KickedBody]),
        S::TkJumpkick => T::on_target(&[E::Chemical3, E::QuakeBody2]),
        S::SlStin => T::on_target(&[E::Stin, E::QuakeBody3]),
        S::SlStun => T::on_target(&[E::Stin3, E::HitLine4]),
        S::SlSma => T::on_target(&[E::Ef4WayBody, E::Stin2, E::HitLine6, E::HitTexture]),
        S::SgHate => T::on_target(&[E::Hated]),

        S::SlKaahi => T::on_target(&[E::Hated]),
        S::SlKaupe => T::on_target(&[E::BlueBody]),
        S::SlKaizel => T::on_target(&[E::Hated, E::Kaizel]),
        S::SlKaite => T::on_target(&[E::ReflectBody, E::BlueBody]),
        S::CgMarionette => T::on_target(&[E::PinkBody]),
        S::SlSwoo => T::on_target(&[E::BabyBody, E::M07]),
        S::SlSke => T::on_target(&[E::AsuraBodyMonster]),
        S::SlSka => T::on_target(&[E::SteelBody, E::GumGang2]),
        S::SlAlchemist
        | S::SlMonk
        | S::SlStar
        | S::SlSage
        | S::SlCrusader
        | S::SlSupernovice
        | S::SlKnight
        | S::SlWizard
        | S::SlPriest
        | S::SlBarddancer
        | S::SlRogue
        | S::SlAssasin
        | S::SlBlacksmith
        | S::SlHunter
        | S::SlSoullinker
        | S::SlHigh
        | S::SlDeathknight
        | S::SlCollector
        | S::SlNinja
        | S::SlGunner => T::on_target(&[E::SoulLink, E::AsuraBody]),

        S::GsPiercingshot => T::on_target(&[E::Chemical4]),
        S::NjSyuriken => T::on_target(&[E::ThrowItem7]),
        S::NjKunai => T::on_target(&[E::ThrowItem8]),
        S::NjHuuma => T::on_target(&[E::ThrowItem9]),
        S::NjZenynage => T::on_target(&[E::ThrowItem10]),
        S::NjHuujin => T::on_target(&[E::Stin4]),
        S::NjKamaitachi => T::on_target(&[E::Stin5]),
        S::GsFling => T::on_target(&[E::RedHit]),
        S::GsFullbuster => T::on_target(&[E::M02]),
        S::GsSpreadattack => T::on_target(&[E::SpreadAttack]),
        S::GsDust => T::on_target(&[E::Bash3d5]),
        S::GsRapidshower => T::on_target(&[E::RapidShower]),
        S::GsMagicalbullet => T::on_target(&[E::MagicalBullet]),
        S::GsTracking => T::on_target(&[E::Tracking]),
        S::GsTripleaction => T::on_target(&[E::TripleAction]),
        S::GsBullseye => T::on_target(&[E::Bullseye]),
        S::GsDisarm => T::on_target(&[E::RgCoin3]),
        S::NjKouenka => T {
            on_target: &[E::Kouenka],
            hit: &[E::FireHit],
            ..Default::default()
        },
        S::NjHyousensou => T {
            on_target: &[E::Hyousensou],
            hit: &[E::ColdHit],
            ..Default::default()
        },
        S::NjKirikage => T::on_target(&[E::Kirikage]),
        S::NjKasumikiri => T::on_target(&[E::Kasumikiri]),
        S::NjIssen => T::on_target(&[E::Issen]),
        S::NjBakuenryu => T::on_target(&[E::Baku]),

        S::HfliMoon => T::on_target(&[E::Hflimoon1]),
        S::HfliSbr44 => T::on_target(&[E::Hflimoon3, E::Ef4WayBody]),
        S::WeFemale => T::on_target(&[E::AbsorbSpirits]),
        S::WeMale => T::on_target(&[E::Heal]),
        S::HlifHeal => T::on_target(&[E::Heal4]),
        S::WeBaby => T::on_target(&[E::Baby]),
        S::AllResurrection => T::on_target(&[E::Resurrection, E::Revive]),
        S::AllPartyflee => T::on_target(&[E::FlowerLeaf]),

        S::NpcStop => T::on_target(&[E::NpcStop]),
        S::NpcWeaponbraker => T::on_target(&[E::StripWeapon]),
        S::NpcDarkstrike => T {
            before_hit: &[E::SoulStrike2],
            ..Default::default()
        },
        S::NpcDarkthunder => T {
            on_target: &[E::Yufitel],
            hit: &[E::Yufitel2],
            ..Default::default()
        },
        S::NpcWidefreeze => T::on_target(&[E::StormGust]),
        S::NpcWidesilence
        | S::NpcWidestun
        | S::NpcWidestone
        | S::NpcWidesleep
        | S::NpcWideconfuse => T::on_target(&[E::DarkCasting]),
        S::NpcRangeattack => T::on_target(&[E::SpearBmr]),
        S::NpcDarkcross => T::on_target(&[E::HolyCross]),
        S::NpcShieldbrake => T::on_target(&[E::StripShield]),
        S::NpcArmorbrake => T::on_target(&[E::StripArmor]),
        S::NpcHelmbrake => T::on_target(&[E::StripHelm]),
        S::NpcCriticalwound => T::on_target(&[E::CriticalWound]),
        S::NpcSlowcast => T::on_target(&[E::NpcSlowCast]),
        S::NpcExpulsion => T::on_target(&[E::Intimidate]),
        S::NpcHelljudgement => T::hit(&[E::Devil]),
        S::NpcMentalbreaker => T::hit(&[E::MentalBreak]),
        S::NpcMagicalattack => T::hit(&[E::MagicalAttHit]),
        S::NpcComboattack => T::hit(&[E::ComboAttack1]),
        S::NpcGuidedattack => T::hit(&[E::GuidedAttack]),
        S::NpcPoison => T::hit(&[E::EnchantPoison]),
        S::NpcSilenceattack => T::hit(&[E::SilenceAttack]),
        S::NpcStunattack => T::hit(&[E::StunAttack]),
        S::NpcPetrifyattack => T::hit(&[E::PetrifyAttack]),
        S::NpcCurseattack => T::hit(&[E::CurseAttack]),
        S::NpcSleepattack => T::hit(&[E::SleepAttack]),
        S::NpcWaterattack => T::hit(&[E::ColdHit]),
        S::NpcGroundattack => T::hit(&[E::EarthHit]),
        S::NpcFireattack | S::NpcFirebreath => T::hit(&[E::FireHit]),
        S::NpcWindattack => T::hit(&[E::WindHit]),
        S::NpcPoisonattack => T::hit(&[E::PoisonAttack]),
        S::NpcHolyattack => T::hit(&[E::HolyHit]),
        S::NpcDarknessattack => T::hit(&[E::DarkAttack]),
        S::NpcTelekinesisattack => T::hit(&[E::Telekhit]),
        S::NpcBlooddrain => T::hit(&[E::BloodDrain]),
        S::NpcEnergydrain => T::hit(&[E::EnergyDrain]),
        S::NpcDarkbreath => T::hit(&[E::DarkBreath]),

        _ => T::default(),
    }
}

/// The Taekwon, Star Gladiator and Soul Linker block, and everything the skill
/// list registers after it, show no impact spark of their own.
fn skips_generic_hit(skill: SkillEnum) -> bool {
    let id = skill.id();
    (SkillEnum::TkRun.id()..=SkillEnum::SlSka.id()).contains(&id) || id >= SkillEnum::TkMission.id()
}

/// The spark the attack itself puts on the target, independent of the skill's
/// own marker: a plain hit, an elemental one, or nothing.
fn generic_hit_effect(
    skill: Option<SkillEnum>,
    is_crit: bool,
    attacker_job: JobName,
) -> &'static [EffectId] {
    use EffectId as E;
    use SkillEnum as S;
    let Some(skill) = skill else {
        return match () {
            _ if is_crit => &[E::Hit2, E::Hit1],
            _ if attacker_job.is_taekwon() => &[E::HitLine7],
            _ => &[E::Hit1],
        };
    };
    match merc_skill_base(skill) {
        S::MgFirebolt | S::MgFireball | S::SmMagnum => &[E::FireHit],
        S::MgColdbolt | S::MgFrostdiver => &[E::ColdHit],
        S::MgLightningbolt => &[E::WindHit],
        S::WzEarthspike | S::WzHeavendrive => &[E::EarthHit],
        S::AllResurrection => &[E::HolyHit],
        S::NpcDarknessattack => &[E::HitDark],
        S::SlStin | S::SlStun => &[E::BlueHit],
        S::KnPierce
        | S::KnBrandishspear
        | S::KnSpearstab
        | S::KnSpearboomerang
        | S::HtBlitzbeat
        | S::LkSpiralpierce
        | S::NpcWaterattack
        | S::NpcGroundattack
        | S::NpcFireattack
        | S::NpcFirebreath
        | S::NpcWindattack
        | S::NpcPoisonattack
        | S::NpcHolyattack
        | S::NpcUndeadattack => &[],
        other if skips_generic_hit(other) => &[],
        _ => &[E::Hit1],
    }
}

/// `hit_index` is the hit's position within its damage packet. The skill marker
/// is launched once per packet: a marker like `Yufitelhit` repeats itself over
/// its own lifetime, so one per hit would stack copies of that repeat.
pub fn derive_hit_effect(
    skill: Option<SkillEnum>,
    is_crit: bool,
    attacker_job: JobName,
    target_is_self: bool,
    hit_index: u16,
) -> HitEffects {
    if target_is_self {
        return HitEffects::default();
    }
    let table = skill.map_or(&[][..], |s| target_skill_effects(s).hit);
    let spins_target = table.contains(&EffectId::SonicBlowHit);
    HitEffects {
        generic: generic_hit_effect(skill, is_crit, attacker_job),
        skill: if spins_target || hit_index > 0 {
            &[]
        } else {
            table
        },
        spins_target,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bowling_bash_splits_cast_onto_caster_and_hit_onto_target() {
        let caster = caster_skill_effects(SkillEnum::KnBowlingbash);
        assert_eq!(caster.cast, &[EffectId::BowlingSelf]);
        let casting = casting_skill(SkillEnum::KnBowlingbash);
        assert!(casting.hide_cast_bar && casting.hide_cast_aura);
        assert_eq!(
            target_skill_effects(SkillEnum::KnBowlingbash).hit,
            &[EffectId::BowlingBash]
        );
    }

    #[test]
    fn resurrection_on_undead_keeps_only_the_holy_spark() {
        use SkillEnum as S;
        assert_eq!(
            target_skill_effects(S::AllResurrection).on_target,
            &[EffectId::Resurrection, EffectId::Revive]
        );
        assert!(suppresses_visuals_on_damage(S::AllResurrection, 1200));
        assert!(!suppresses_visuals_on_damage(S::AllResurrection, 0));
        assert!(!suppresses_visuals_on_damage(S::PrKyrie, 1200));

        let hit = derive_hit_effect(Some(S::AllResurrection), false, JobName::Priest, false, 0);
        assert_eq!(hit.generic, &[EffectId::HolyHit]);
    }

    #[test]
    fn same_slot_stack_keeps_every_effect() {
        assert_eq!(
            caster_skill_effects(SkillEnum::MoExplosionspirits).cast,
            &[EffectId::GumGang, EffectId::GumGang2]
        );
    }

    #[test]
    fn mercenary_skills_inherit_base_skill_visuals() {
        use SkillEnum as S;
        for (merc, base) in [
            (S::MsMagnum, S::SmMagnum),
            (S::MaDouble, S::AcDouble),
            (S::MlSpiralpierce, S::LkSpiralpierce),
            (S::MerMagnificat, S::PrMagnificat),
        ] {
            assert_eq!(merc_skill_base(merc), base);
            assert_eq!(caster_skill_effects(merc), caster_skill_effects(base));
            assert_eq!(target_skill_effects(merc), target_skill_effects(base));
        }
        assert_eq!(
            caster_skill_effects(S::MsMagnum).cast,
            &[EffectId::MagnumBreak]
        );
        // Support buffs have no dedicated effect in the original game.
        assert_eq!(merc_skill_base(S::MerQuicken), S::MerQuicken);
        assert!(caster_skill_effects(S::MerQuicken).cast.is_empty());
        assert_eq!(merc_skill_base(S::MaDouble), S::AcDouble);
        assert_eq!(merc_skill_base(S::SmBash), S::SmBash);
    }

    #[test]
    fn npc_monster_skills_launch_on_correct_actor() {
        use EffectId as E;
        use SkillEnum as S;
        for (skill, effect) in [
            (S::NpcChangewater, E::ChangeCold),
            (S::NpcChangefire, E::ChangeFire),
            (S::NpcSelfdestruction, E::SuiExplosion),
            (S::NpcSummonslave, E::SummonSlave),
            (S::NpcPowerup, E::GumGangNpc),
        ] {
            assert_eq!(caster_skill_effects(skill).cast, &[effect], "{skill:?}");
            assert!(
                target_skill_effects(skill).on_target.is_empty(),
                "{skill:?}"
            );
        }
        for (skill, effect) in [
            (S::NpcStop, E::NpcStop),
            (S::NpcWeaponbraker, E::StripWeapon),
            (S::HlifHeal, E::Heal4),
        ] {
            assert_eq!(
                target_skill_effects(skill).on_target,
                &[effect],
                "{skill:?}"
            );
            assert!(caster_skill_effects(skill).cast.is_empty(), "{skill:?}");
        }
    }

    /// A one-shot cast/grant effect must play once and stop — a finite,
    /// non-repeating [`EffectSpec`] — so it flashes rather than lingering as an
    /// aura (which is the persistent status path's job).
    /// Body-light effects that still resolve to `Noop`: they recolour or overlay
    /// the actor's own sprite layers, which the effect channel cannot express yet.
    const UNRENDERED_BODY_LIGHT: &[EffectId] = &[EffectId::AsuraBodyMonster];

    fn plays_once(id: EffectId) -> bool {
        use crate::spec::EffectSpec::*;
        match crate::table::effect_spec(id) {
            Some(
                Str {
                    duration_ms,
                    repeat,
                    ..
                }
                | Spr {
                    duration_ms,
                    repeat,
                    ..
                },
            ) => !repeat && duration_ms < u32::MAX,
            Some(Custom) => crate::table::custom_duration_ms(id) < u32::MAX,
            Some(SprBurst { duration_ms, .. }) => duration_ms < u32::MAX,
            // A Noop renders nothing at all, so it cannot be said to play once.
            Some(Noop) => false,
            None => true,
        }
    }

    #[test]
    fn auto_guard_and_parrying_launch_guard_effect() {
        use SkillEnum as S;
        for skill in [S::CrAutoguard, S::MlAutoguard, S::LkParrying, S::MsParrying] {
            assert_eq!(
                caster_skill_effects(skill).cast,
                &[EffectId::Guard],
                "{skill:?}"
            );
            assert!(
                target_skill_effects(skill).on_target.is_empty(),
                "{skill:?}"
            );
        }
    }

    #[test]
    fn one_shot_cast_buffs_flash_once_at_use() {
        use EffectId as E;
        use SkillEnum as S;
        let cases: &[(S, &[EffectId])] = &[
            (S::SmEndure, &[E::Endure]),
            (S::KnTwohandquicken, &[E::TwoHandQuicken]),
            (S::KnOnehand, &[E::TwoHandQuicken]),
            // A. previously wrongly-persistent self buffs — flashed once at cast.
            (S::CrReflectshield, &[E::ReflectShield]),
            (S::CrDefender, &[E::Defender]),
            (S::CrShrink, &[E::Shrink]),
            (S::BsAdrenaline, &[E::HasteUp]),
            (S::BsAdrenaline2, &[E::HasteUp]),
            (S::BsMaximize, &[E::MaxPower]),
            (S::McLoud, &[E::Loud]),
            (S::WsMeltdown, &[E::Meltdown]),
            (S::WsCartboost, &[E::CartBoost]),
            // D. split — the burst rides the cast, the persistent half the status.
            (S::LkAurablade, &[E::AuraBlade, E::AuraBlade2]),
            // E. genuinely-persistent buffs also flash their body once at cast.
            (S::MgEnergycoat, &[E::EnergyCoat]),
            (S::BsOverthrust, &[E::OverThrust]),
            (S::WsOverthrustmax, &[E::OverThrust]),
            (S::CrSpearquicken, &[E::SpearQuicken]),
            (S::MoSteelbody, &[E::SteelBody, E::GumGang2]),
            // F. Star Gladiator comfort + Taekwon seven-wind.
            (S::SgSunComfort, &[E::FlowerCast, E::Hated]),
            (S::TkSevenwind, &[E::StormKick3, E::BeginAsura1]),
        ];
        assert_eq!(sevenwind_aura(1), E::BeginAsura1);
        assert_eq!(sevenwind_aura(4), E::BeginAsura4);
        assert_eq!(sevenwind_aura(7), E::BeginAsura7);
        assert_eq!(sevenwind_aura(99), E::BeginAsura7);
        assert_eq!(sevenwind_aura(0), E::BeginAsura1);
        for &(skill, expected) in cases {
            assert_eq!(caster_skill_effects(skill).cast, expected, "{skill:?}");
            for &id in expected {
                if UNRENDERED_BODY_LIGHT.contains(&id) {
                    continue;
                }
                assert!(plays_once(id), "{skill:?}: {id:?} must play once, not loop");
            }
        }
    }

    #[test]
    fn target_grant_buffs_flash_once_on_the_recipient() {
        use EffectId as E;
        use SkillEnum as S;
        let cases: &[(S, &[EffectId])] = &[
            // B. per-target status grants — flashed once on the recipient.
            (S::SlKaahi, &[E::Hated]),
            (S::SlKaupe, &[E::BlueBody]),
            (S::SlKaizel, &[E::Hated, E::Kaizel]),
            (S::CgMarionette, &[E::PinkBody]),
            // D. split — the burst on cast, the persistent half on the status.
            (S::SlKaite, &[E::ReflectBody, E::BlueBody]),
            // E. Magic Power / Assumptio also flash their body once at cast.
            (S::HwMagicpower, &[E::LightBlade]),
            (S::HpAssumptio, &[E::Assumptio, E::Assumptio2]),
            // F. Soul Linker job links, transforms, and Splasher's poison.
            (S::SlHigh, &[E::SoulLink, E::AsuraBody]),
            (S::SlSwoo, &[E::BabyBody, E::M07]),
            (S::SlSke, &[E::AsuraBodyMonster]),
            (S::SlSka, &[E::SteelBody, E::GumGang2]),
            (S::AsSplasher, &[E::EnchantPoison, E::Splasher]),
        ];
        for &(skill, expected) in cases {
            assert_eq!(target_skill_effects(skill).on_target, expected, "{skill:?}");
            for &id in expected {
                if UNRENDERED_BODY_LIGHT.contains(&id) {
                    continue;
                }
                assert!(plays_once(id), "{skill:?}: {id:?} must play once, not loop");
            }
        }
        // Marionette's caster line + pink body flash on the caster too.
        assert_eq!(
            caster_skill_effects(S::CgMarionette).cast,
            &[E::LineLink3, E::PinkBody]
        );
    }

    #[test]
    fn begin_cast_circle_is_per_skill_neutral_colored_and_special() {
        assert_eq!(
            begin_cast_effect(SkillEnum::MgFirebolt),
            &[EffectId::BeginSpell]
        );
        assert_eq!(
            begin_cast_effect(SkillEnum::SaElementwater),
            &[EffectId::BeginSpell2]
        );
        assert_eq!(
            begin_cast_effect(SkillEnum::HpAssumptio),
            &[EffectId::BeginSpell6]
        );
        assert_eq!(
            begin_cast_effect(SkillEnum::MoExtremityfist),
            &[EffectId::BeginAsura]
        );
        assert!(begin_cast_effect(SkillEnum::MoBodyrelocation).is_empty());
        assert!(casting_skill(SkillEnum::KnBowlingbash).hide_cast_aura);
    }

    #[test]
    fn spiral_pierce_begin_is_a_body_flash_that_survives_a_hidden_cast_aura() {
        assert_eq!(
            begin_cast_effect(SkillEnum::LkSpiralpierce),
            &[EffectId::PierceBody]
        );
        assert!(casting_skill(SkillEnum::LkSpiralpierce).hide_cast_aura);
        assert!(
            !is_cast_circle(EffectId::PierceBody),
            "body flash is not a circle"
        );
        assert!(is_cast_circle(EffectId::BeginSpell));
        assert!(is_cast_circle(EffectId::BeginSpell6));
        assert!(is_cast_circle(EffectId::BlueCasting));
    }

    #[test]
    fn high_jump_leap_is_a_begin_effect_landing_is_a_cast_effect_with_no_cast_bar() {
        let casting = casting_skill(SkillEnum::TkHighjump);
        assert_eq!(casting.begin, &[EffectId::JumpBody, EffectId::Peong]);
        assert!(casting.hide_cast_bar);
        assert_eq!(
            caster_skill_effects(SkillEnum::TkHighjump).cast,
            &[EffectId::LandBody]
        );
    }

    #[test]
    fn damage_skills_fire_their_execution_glyph_not_a_cast_circle() {
        assert_eq!(
            fire_glyph_effect(SkillEnum::KnBrandishspear),
            &[EffectId::Brandish2]
        );
        assert_eq!(
            fire_glyph_effect(SkillEnum::AcChargearrow),
            &[EffectId::Bash]
        );
        assert!(begin_cast_effect(SkillEnum::KnBrandishspear).is_empty());
        assert!(casting_skill(SkillEnum::KnBrandishspear).hide_cast_aura);
    }

    #[test]
    fn sight_and_ruwach_show_no_cast_flash_only_the_option_driven_aura() {
        // The original fires nothing at cast for these detect skills; the aura
        // rides the OPTION_SIGHT / OPTION_RUWACH state instead.
        assert!(caster_skill_effects(SkillEnum::MgSight).cast.is_empty());
        assert!(caster_skill_effects(SkillEnum::AlRuwach).cast.is_empty());
    }

    #[test]
    fn prepare_kick_stances_flash_the_caster_blue() {
        for s in [
            SkillEnum::TkReadystorm,
            SkillEnum::TkReadydown,
            SkillEnum::TkReadyturn,
            SkillEnum::TkReadycounter,
            SkillEnum::TkDodge,
        ] {
            assert_eq!(caster_skill_effects(s).cast, &[EffectId::TaeReady], "{s:?}");
        }
    }

    #[test]
    fn storm_kick_flashes_on_the_caster() {
        // The original's no-damage handler fires EF_STORMKICK on the caster even
        // though the skill is dispatched on the damage path (it also sends the
        // no-damage packet).
        assert_eq!(
            caster_skill_effects(SkillEnum::TkStormkick).cast,
            &[EffectId::StormKick]
        );
    }

    #[test]
    fn champion_combo_skills_route_their_body_recolors() {
        assert_eq!(
            caster_skill_effects(SkillEnum::ChTigerfist).cast,
            &[EffectId::Bash3d2, EffectId::GumGang3]
        );
        assert_eq!(
            target_skill_effects(SkillEnum::ChPalmstrike).on_target,
            &[EffectId::HitLine2]
        );
        assert_eq!(
            caster_skill_effects(SkillEnum::ChChaincrush).cast,
            &[EffectId::GumGang3]
        );
        assert_eq!(
            target_skill_effects(SkillEnum::ChChaincrush).on_target,
            &[EffectId::Chemical2]
        );
    }

    #[test]
    fn neutral_begin_circle_recolors_by_skill_element() {
        assert_eq!(beginspell_for_element(3), EffectId::BeginSpell3);
        assert_eq!(beginspell_for_element(1), EffectId::BeginSpell2);
        assert_eq!(beginspell_for_element(4), EffectId::BeginSpell5);
        assert_eq!(beginspell_for_element(0), EffectId::BeginSpell);
        assert_eq!(beginspell_for_element(99), EffectId::BeginSpell);
    }

    #[test]
    fn cast_glyphs_cover_the_cast_time_skills_missing_them() {
        use EffectId as E;
        use SkillEnum as S;
        assert_eq!(begin_cast_effect(S::GsBullseye), &[E::BlueCasting]);
        assert_eq!(begin_cast_effect(S::SlPriest), &[E::BlueCasting]);
        assert_eq!(begin_cast_effect(S::NjKouenka), &[E::BeginSpell3]);
        assert_eq!(begin_cast_effect(S::NjHyousensou), &[E::BeginSpell2]);
        assert_eq!(begin_cast_effect(S::NjHuujin), &[E::BeginSpell5]);
        assert_eq!(begin_cast_effect(S::AlWarp), &[E::BeginSpell]);
        assert_eq!(begin_cast_effect(S::KnChargeatk), &[E::BeginSpell6]);
        assert_eq!(begin_cast_effect(S::HtBlitzbeat), &[E::Bash]);
        assert_eq!(begin_cast_effect(S::AmDemonstration), &[E::Bash]);
        assert_eq!(begin_cast_effect(S::AmSpheremine), &[E::Bash]);
        assert_eq!(begin_cast_effect(S::AmCannibalize), &[E::BeginSpell]);
        assert_eq!(begin_cast_effect(S::BaMusicalstrike), &[E::Bash]);
        assert_eq!(begin_cast_effect(S::DcThrowarrow), &[E::Bash]);
        assert_eq!(begin_cast_effect(S::StChasewalk), &[E::CastSpin]);
        assert_eq!(begin_cast_effect(S::AmTwilight2), &[E::Twilight2]);
    }

    #[test]
    fn wedding_skills_cast_couple_and_heart_circles() {
        use EffectId as E;
        use SkillEnum as S;
        assert_eq!(begin_cast_effect(S::WeMale), &[E::CoupleCasting]);
        assert_eq!(begin_cast_effect(S::WeFemale), &[E::HeartCasting]);
        assert_eq!(
            caster_skill_effects(S::WeCallpartner).cast,
            &[E::CoupleCasting]
        );
        assert!(is_cast_circle(E::CoupleCasting));
        assert!(is_cast_circle(E::HeartCasting));
        assert_eq!(target_skill_effects(S::WeMale).on_target, &[E::Heal]);
        assert_eq!(
            target_skill_effects(S::WeFemale).on_target,
            &[E::AbsorbSpirits]
        );
    }

    #[test]
    fn actor_swap_specials_render_on_position() {
        use EffectId as E;
        use SkillEnum as S;

        for (skill, effect) in [
            (S::SnSharpshooting, E::TripleAttack2),
            (S::CgArrowvulcan, E::TripleAttack3),
            (S::AsGrimtooth, E::Grimtooth),
            (S::AscBreaker, E::SoulBreaker),
            (S::CrShieldboomerang, E::ShieldBoomerang),
            (S::MoFingeroffensive, E::Tanji),
            (S::RgBackstap, E::BackStap),
            (S::RgStealcoin, E::StealCoin),
            (S::GsPiercingshot, E::Chemical4),
            (S::NjSyuriken, E::ThrowItem7),
            (S::NjHuuma, E::ThrowItem9),
            (S::NjHuujin, E::Stin4),
            (S::SlStin, E::Stin),
            (S::SlStun, E::Stin3),
            (S::SlSma, E::Stin2),
            (S::TkJumpkick, E::Chemical3),
        ] {
            assert!(
                target_skill_effects(skill).on_target.contains(&effect),
                "{skill:?}: {effect:?} must render on the target"
            );
            assert!(
                !caster_skill_effects(skill).cast.contains(&effect),
                "{skill:?}: {effect:?} must not stay on the caster"
            );
        }

        assert!(
            caster_skill_effects(S::ChChaincrush)
                .cast
                .contains(&E::GumGang3)
        );
        assert!(
            !target_skill_effects(S::ChChaincrush)
                .on_target
                .contains(&E::GumGang3)
        );
        assert!(
            target_skill_effects(S::ChChaincrush)
                .on_target
                .contains(&E::Chemical2)
        );

        assert!(
            caster_skill_effects(S::TkJumpkick)
                .cast
                .contains(&E::JumpKick)
        );
    }
    #[test]
    fn assassin_cross_meteor_assault_and_steal() {
        use EffectId as E;
        use SkillEnum as S;

        assert_eq!(begin_cast_effect(S::AscMeteorassault), &[E::BeginSpell7]);
        assert!(
            caster_skill_effects(S::AscMeteorassault)
                .cast
                .contains(&E::SoulBreaker2)
        );
        assert!(
            target_skill_effects(S::AscMeteorassault)
                .on_target
                .is_empty()
        );

        assert!(
            target_skill_effects(S::TfSteal)
                .on_target
                .contains(&E::Steal)
        );
        assert!(caster_skill_effects(S::TfSteal).cast.is_empty());
    }

    #[test]
    fn unmapped_skill_fires_nothing_on_either_actor() {
        assert_eq!(
            caster_skill_effects(SkillEnum::MoBodyrelocation),
            CasterSkillEffects::default()
        );
        assert_eq!(
            target_skill_effects(SkillEnum::MoBodyrelocation),
            TargetSkillEffects::default()
        );
    }

    #[test]
    fn ground_cast_classifier_matches_skill_db_target_type() {
        for s in [
            SkillEnum::MgThunderstorm,
            SkillEnum::WzStormgust,
            SkillEnum::WzMeteor,
            SkillEnum::PrSanctuary,
            SkillEnum::HtAnklesnare,
            SkillEnum::SaLandprotector,
        ] {
            assert!(is_ground_cast(s), "{s:?} is TargetType:Ground");
        }
        for s in [
            SkillEnum::MgColdbolt,
            SkillEnum::WzWaterball,
            SkillEnum::WzEarthspike,
            SkillEnum::AlHeal,
        ] {
            assert!(!is_ground_cast(s), "{s:?} targets an entity");
        }
    }

    #[test]
    fn ground_placed_effect_renders_aoe_at_cell_not_caster() {
        use EffectId as E;
        assert_eq!(
            ground_placed_effect(SkillEnum::WzStormgust, 10),
            &[E::StormGust]
        );
        assert_eq!(
            ground_placed_effect(SkillEnum::WzMeteor, 10),
            &[E::MeteorStorm]
        );
        assert_eq!(ground_placed_effect(SkillEnum::WzVermilion, 10), &[E::Lord]);
        assert_eq!(
            ground_placed_effect(SkillEnum::MgThunderstorm, 10),
            &[E::ThunderStorm]
        );
        assert_eq!(
            ground_placed_effect(SkillEnum::CrSlimpitcher, 1),
            &[E::Slim]
        );
        assert_eq!(
            ground_placed_effect(SkillEnum::CrSlimpitcher, 10),
            &[E::Slim3]
        );
        assert!(ground_placed_effect(SkillEnum::SaVolcano, 5).is_empty());
        assert!(ground_placed_effect(SkillEnum::WzIcewall, 5).is_empty());
    }

    fn hit_markers(skill: Option<SkillEnum>, is_crit: bool, job: JobName) -> Vec<EffectId> {
        derive_hit_effect(skill, is_crit, job, false, 0)
            .iter()
            .collect()
    }

    #[test]
    fn hit_derivation_follows_attack_type_then_skill_table() {
        use EffectId as E;
        use JobName::{Novice, Taekwon};
        use SkillEnum as S;
        assert_eq!(hit_markers(None, false, Novice), [E::Hit1]);
        assert_eq!(hit_markers(None, true, Novice), [E::Hit2, E::Hit1]);
        assert_eq!(hit_markers(None, false, Taekwon), [E::HitLine7]);
        assert!(
            derive_hit_effect(None, true, Novice, true, 0).is_empty(),
            "a self-inflicted hit shows no spark"
        );

        assert_eq!(
            hit_markers(Some(S::MgColdbolt), false, Novice),
            [E::ColdHit]
        );
        assert_eq!(
            hit_markers(Some(S::MoBodyrelocation), false, Novice),
            [E::Hit1]
        );
        assert!(hit_markers(Some(S::TkStormkick), false, Novice).is_empty());
    }

    #[test]
    fn mob_skills_get_their_own_cast_projectile_and_spark() {
        use EffectId as E;
        use JobName::Novice;
        use SkillEnum as S;

        assert_eq!(begin_cast_effect(S::NpcDarkstrike), &[E::BeginSpell]);
        assert_eq!(
            target_skill_effects(S::NpcDarkstrike).before_hit,
            &[E::SoulStrike2]
        );
        assert_eq!(
            hit_markers(Some(S::NpcDarkstrike), false, Novice),
            [E::Hit1]
        );

        assert_eq!(begin_cast_effect(S::NpcUndeadattack), &[E::DarkCasting]);
        assert!(hit_markers(Some(S::NpcUndeadattack), false, Novice).is_empty());

        // The elemental mob attacks drop the plain spark and keep only the
        // elemental one; Darkness Attack shows both.
        assert_eq!(
            hit_markers(Some(S::NpcFireattack), false, Novice),
            [E::FireHit]
        );
        assert_eq!(
            hit_markers(Some(S::NpcDarknessattack), false, Novice),
            [E::HitDark, E::DarkAttack]
        );

        let darkthunder = target_skill_effects(S::NpcDarkthunder);
        assert_eq!(darkthunder.on_target, &[E::Yufitel]);
        assert_eq!(darkthunder.hit, &[E::Yufitel2]);

        assert_eq!(
            target_skill_effects(S::NpcShieldbrake).on_target,
            &[E::StripShield]
        );
        assert_eq!(
            caster_skill_effects(S::NpcPulsestrike).cast,
            &[E::SoulBreaker2]
        );
    }

    #[test]
    fn a_skill_marker_stacks_on_top_of_the_generic_spark() {
        use EffectId as E;
        use SkillEnum as S;
        assert_eq!(
            hit_markers(Some(S::McMammonite), false, JobName::Novice),
            [E::Hit1, E::Coin]
        );
        assert_eq!(
            hit_markers(Some(S::WzStormgust), false, JobName::Novice),
            [E::Hit1, E::ColdHit]
        );
        // Pierce is one of the skills whose spark the original switches off.
        assert_eq!(
            hit_markers(Some(S::KnPierce), false, JobName::Novice),
            [E::Pierce]
        );

        let sonic = derive_hit_effect(Some(S::AsSonicblow), false, JobName::Novice, false, 0);
        assert!(sonic.spins_target);
        assert_eq!(sonic.iter().collect::<Vec<_>>(), [E::Hit1]);
    }

    #[test]
    fn the_skill_marker_lands_once_per_packet_while_the_spark_lands_per_hit() {
        use EffectId as E;
        let hit =
            |i| derive_hit_effect(Some(SkillEnum::WzJupitel), false, JobName::Wizard, false, i);

        assert_eq!(hit(0).skill, &[E::Yufitelhit]);
        assert!(hit(1).skill.is_empty());
        assert!(hit(11).skill.is_empty());
        for i in [0, 1, 11] {
            assert_eq!(hit(i).generic, &[E::Hit1], "hit {i}");
        }
    }

    #[test]
    fn damage_skill_slots_drive_projectile_landing_and_cast() {
        let soulstrike = target_skill_effects(SkillEnum::MgSoulstrike);
        assert_eq!(soulstrike.before_hit, &[EffectId::SoulStrike]);
        assert!(soulstrike.on_target.is_empty());

        let coldbolt = target_skill_effects(SkillEnum::MgColdbolt);
        assert_eq!(coldbolt.on_target, &[EffectId::IceArrow]);
        assert!(coldbolt.before_hit.is_empty());

        assert_eq!(
            caster_skill_effects(SkillEnum::WzStormgust).cast,
            &[EffectId::StormGust]
        );
    }

    #[test]
    fn target_effect_ids_match_the_original() {
        // Living target gets the green heal (the undead/demon damage path fires
        // Heal3 separately, wired in the attack-effect handler).
        assert_eq!(
            target_skill_effects(SkillEnum::AlHeal).on_target,
            &[EffectId::Heal]
        );

        let frostdiver = target_skill_effects(SkillEnum::MgFrostdiver);
        assert_eq!(frostdiver.before_hit, &[EffectId::FrostDiver]);
        assert!(frostdiver.on_target.is_empty());

        assert_eq!(
            target_skill_effects(SkillEnum::LkSpiralpierce).on_target,
            &[EffectId::Magnum2]
        );

        // Acid Demonstration lobs a molotov bottle (Throwitem4), distinct from
        // Acid Terror's plain bottles (Throwitem), then bursts on the target.
        assert_eq!(
            target_skill_effects(SkillEnum::CrAciddemonstration).on_target,
            &[EffectId::ThrowItem4, EffectId::AcidDemon]
        );
        assert_eq!(
            target_skill_effects(SkillEnum::AmAcidterror).on_target,
            &[EffectId::ThrowItem]
        );

        // Both agility buffs tag the target, and both still play the generic
        // cast glyph.
        assert_eq!(
            target_skill_effects(SkillEnum::AlIncagi).on_target,
            &[EffectId::IncAgility]
        );
        assert_eq!(
            target_skill_effects(SkillEnum::AlDecagi).on_target,
            &[EffectId::DecAgility]
        );
        assert_eq!(
            begin_cast_effect(SkillEnum::AlDecagi),
            &[EffectId::BeginSpell]
        );
    }

    #[test]
    fn caster_launched_at_target_effects_land_on_the_target() {
        for (skill, effect) in [
            (SkillEnum::GsFullbuster, EffectId::M02),
            (SkillEnum::GsSpreadattack, EffectId::SpreadAttack),
            (SkillEnum::AsSonicblow, EffectId::SonicBlow),
        ] {
            assert!(
                target_skill_effects(skill).on_target.contains(&effect),
                "{skill:?}"
            );
            assert!(
                !caster_skill_effects(skill).cast.contains(&effect),
                "{skill:?}"
            );
        }
        assert!(
            caster_skill_effects(SkillEnum::AsSonicblow)
                .cast
                .contains(&EffectId::SonicBlow2)
        );
    }

    #[test]
    fn turn_undead_burst_anchors_on_the_caster() {
        let tu = SkillEnum::PrTurnundead;
        assert!(
            caster_skill_effects(tu)
                .cast
                .contains(&EffectId::TurnUndead)
        );
        assert!(
            !target_skill_effects(tu)
                .on_target
                .contains(&EffectId::TurnUndead)
        );
        assert_eq!(target_skill_effects(tu).hit, &[EffectId::HolyHit]);
    }

    #[test]
    fn on_target_projectiles_are_classified_as_trails() {
        use crate::effect_queue::is_trail_effect;
        for skill in [
            SkillEnum::MgFireball,
            SkillEnum::WzWaterball,
            SkillEnum::WzJupitel,
            SkillEnum::KnSpearboomerang,
            SkillEnum::AlDemonbane,
        ] {
            for e in target_skill_effects(skill).on_target {
                assert!(
                    is_trail_effect(*e),
                    "{e:?} on {skill:?} must be a trail effect"
                );
            }
        }
        assert!(!is_trail_effect(EffectId::IceArrow));
    }

    #[test]
    fn every_reachable_skill_projectile_has_a_reach_time() {
        use crate::effect_queue::{is_trail_effect, trail_arrival_secs};
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let mut missing = std::collections::BTreeSet::new();
        for id in 1u32..=745 {
            let Ok(skill) = std::panic::catch_unwind(|| SkillEnum::from_id(id)) else {
                continue;
            };
            let t = target_skill_effects(skill);
            for e in caster_skill_effects(skill)
                .cast
                .iter()
                .chain(t.on_target.iter())
                .chain(t.before_hit.iter())
            {
                if is_trail_effect(*e) && trail_arrival_secs(*e, 50.0).is_none() {
                    missing.insert(format!("{e:?}"));
                }
            }
        }
        std::panic::set_hook(prev);
        assert!(
            missing.is_empty(),
            "trail projectiles in a skill slot with no reach time: {missing:?}"
        );
    }

    #[test]
    fn envenom_shows_the_bash_glyph_on_every_channel() {
        use EffectId as E;
        use SkillEnum as S;
        assert_eq!(fire_glyph_effect(S::TfPoison), &[E::Bash]);
        let t = target_skill_effects(S::TfPoison);
        assert!(t.on_target.is_empty());
        assert_eq!(t.hit, &[E::Hit2]);

        let first = derive_hit_effect(Some(S::TfPoison), false, JobName::Thief, false, 0);
        assert_eq!(first.generic, &[E::Hit1]);
        assert_eq!(first.skill, &[E::Hit2]);
        let second = derive_hit_effect(Some(S::TfPoison), false, JobName::Thief, false, 1);
        assert!(second.skill.is_empty());
    }

    #[test]
    fn attacked_table_markers_ride_the_damage_not_the_use_packet() {
        use EffectId as E;
        use SkillEnum as S;
        for (skill, effect) in [
            (S::MgNapalmbeat, E::Hit2),
            (S::MgFrostdiver, E::FrostDiver2),
            (S::HtBlitzbeat, E::BlitzBeat),
            (S::SnFalconassault, E::BlitzBeat),
        ] {
            let t = target_skill_effects(skill);
            assert_eq!(t.hit, &[effect], "{skill:?}");
            assert!(!t.on_target.contains(&effect), "{skill:?}");
        }
        assert_eq!(
            target_skill_effects(S::MgFrostdiver).before_hit,
            &[E::FrostDiver]
        );
        assert_eq!(
            target_skill_effects(S::SnFalconassault).on_target,
            &[E::FalconAssault]
        );

        for (skill, effect) in [
            (S::AcShower, E::Hit2),
            (S::MoCombofinish, E::Hit2),
            (S::ChTigerfist, E::Hit2),
            (S::ChChaincrush, E::Hit2),
        ] {
            assert_eq!(target_skill_effects(skill).hit, &[effect], "{skill:?}");
        }
    }

    #[test]
    fn instant_damage_skills_glyph_at_the_damage_moment() {
        use EffectId as E;
        use SkillEnum as S;
        for skill in [S::SmBash, S::AcDouble, S::McMammonite, S::HtPower] {
            assert_eq!(fire_glyph_effect(skill), &[E::Bash], "{skill:?}");
            assert!(begin_cast_effect(skill).is_empty(), "{skill:?}");
            assert!(caster_skill_effects(skill).cast.is_empty(), "{skill:?}");
        }
        assert_eq!(begin_cast_effect(S::AmSpheremine), &[E::Bash]);
        assert_eq!(begin_cast_effect(S::HtPhantasmic), &[E::Bash]);
        assert!(fire_glyph_effect(S::AmSpheremine).is_empty());
        assert!(begin_cast_effect(S::WsMeltdown).is_empty());
        assert_eq!(caster_skill_effects(S::WsMeltdown).cast, &[E::Meltdown]);
    }
}
