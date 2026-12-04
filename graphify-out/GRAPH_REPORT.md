# Graph Report - rust-ro-client  (2026-12-04)

## Corpus Check
- Large corpus: 672 files · ~761,792 words. Semantic extraction will be expensive (many Claude tokens). Consider running on a subfolder.

## Summary
- 19815 nodes · 45374 edges · 547 communities (487 shown, 60 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 1992 edges (avg confidence: 0.84)
- Token cost: 196,609 total tokens for one docs pass shared by the server and client graphs (code is AST-only, free)

## Main crates and modules

Derived from graph.json (Rust sources only). "Hubs" are the most connected types.

| Crate / dir | Files | Nodes | Hubs |
|---|---|---|---|
| `lib/effects` | 204 | 6676 | `EffectRenderCtx`, `EffectDrawList`, `EffectStatus`, `EffectUpdateCtx`, `Effect` |
| `lib/ui-component` | 84 | 3785 | `BuildCtx`, `Window`, `InGameWindow`, `CharSelectWindow`, `DialogContainer` |
| `lib/game` | 100 | 2781 | `GameEvent`, `Entity`, `Character`, `Item`, `DataTable` |
| `tools` | 55 | 1369 | `State`, `App`, `SpritePreview`, `HotLib`, `SpriteBrowser` |
| `client` | 55 | 1040 | `App`, `Windows`, `GameState`, `Config`, `SessionState` |
| `lib/renderer` | 43 | 953 | `Camera`, `FontAtlas`, `Renderer`, `UiDrawCall`, `EffectHolder` |
| `lib/formats` | 38 | 709 | `GrfArchive`, `FormatError`, `GatFile`, `SpriteAnimationState`, `ActFile` |
| `lib/network` | 6 | 369 | `NetworkCommand`, `Connection`, `Session`, `SessionState`, `ConnectionError` |
| `lib/ui-core` | 14 | 319 | `WidgetId`, `UiFrame`, `ButtonTextures`, `Rect`, `TextInput` |
| `lib/ai` | 7 | 271 | `AiContext`, `CompanionAi`, `AiIntent`, `Tactic`, `Motion` |
| `lib/asset-names` | 6 | 99 | `Dictionary`, `Violation`, `Tree`, `NonAsciiPath`, `ALLOWLIST` |
| `lib/audio` | 7 | 81 | `SoundManager`, `MixerCore`, `Pcm`, `BgmRetry`, `DecodeError` |
| `lib/resources` | 3 | 48 | `HAND_WRITTEN`, `NAMES`, `SEXES`, `SNAPSHOT`, `SNAPSHOT_FILE` |
| `lib/profiling` | 3 | 35 | `PacketTrace`, `Profiler`, `PACKET_TRACE`, `TRACE_EFFECTS`, `TRACE_INPUT` |

Snapshot scope. Excluded: license, `.txt` files, `companion_ai.json`, and whatever `.gitignore` excludes (game assets, `target/`). SQL is not parsed. Community names after the first 30 are derived from their main source file.

## Community Hubs (Navigation)
- game GameEvent definitions
- ui-core frame and widget ids
- ui-component window traits
- ui-component-hot window registry
- ui-component draw helpers
- ui-component inventory and storage
- ui-component menu buttons
- ui-component chat window and tests
- network packet handler
- game entity state
- network packet sender
- game sprite paths
- effects casting visuals
- effects skill visuals
- renderer effect draw queue
- tools effect viewer hot reload
- tools effect viewer
- renderer effect holder
- renderer sprites
- effects skill units
- effects skill mapping
- game inventory and items
- game party and party HUD
- tools GRF audit
- effects render context
- ui-component chat room and dropdown
- renderer camera
- formats GRF and sprite loading
- ui-component homunculus and mercenary
- client app and scenes
- ai engine
- ui-component basic_info_window
- ui-component char_create_window
- ai engine
- ui-component quest_window
- ui-component minimap_window
- formats model
- client overlay
- renderer ground
- renderer model
- ui-component levelup_notification_window
- grf-editor preview
- effects effect_trait
- ui-component char_select_window
- ui-component npc_shop
- src rsw_viewer
- client config
- client game_state
- effects overthrust
- effects cast_circle
- renderer registry
- formats bink
- renderer sprite_projection
- ui-component vending_shop_window
- ui-component mailbox_window
- effects spearbmr
- ui-component guild_window
- ui-component char_select_window
- formats rsw
- formats act
- ui-component npc_dialog
- renderer gr2_model
- game entity_collection
- effects throw_item
- grf-editor app
- effects big_portal
- effects hit_line
- effects energy_drain
- effects ready_portal
- game gr2_model
- effects attack_energy
- effects portal2
- game damage_number
- src app
- effects chemical
- packet_audit zc_coverage_audit
- effects gumgang
- client falcon
- game targeting
- effects blitzbeat
- grf-editor sprite_preview
- renderer effect_sprite
- ui-component character_info_window
- tests grf_build
- asset-names english_by_default
- src effect_viewer
- client entity
- effects fullscreen_overlay
- effects status_up
- rsw-viewer-hot src
- src browser
- game skill_action
- client entity
- ui-component make_item_window
- effects pierce
- effects potion_berserk
- client combat
- effects blessing
- effects bottom_song
- effects table
- game cursor
- ui-component item_list_selection_window
- game tables
- effects foot
- effects endure
- ui-component world_map_window
- ui-component hotkey_bar
- effects aciddemon
- game display_name
- effects pressure
- ui-component trade_window
- renderer texture
- ai tactics
- src gr2_viewer
- effects dome_ring
- effects stormgust
- game item_name_table
- ui-component card_insert_dialog
- effects magnum_break
- effects cloud_projectile
- effects healsp
- effects hit
- effects mapzone
- src controls
- src rendering_viewer
- effects pokjuk
- effects warp_zone
- ui-component confirm_dialog
- effects wink
- effects cloud
- effects bash3d
- effects bottom_magnus
- effects potion_pillar
- effects sma
- effects soul_strike
- effects waterfall
- game path
- formats grf_integration
- effects enhance
- effects twilight
- src overlay
- client connection
- ai context
- renderer water
- effects sonicblowhit
- effects exit
- effects rg_coin
- effects teihit
- game chat_command
- src controls
- client login
- effects bowling_bash
- effects entry
- effects frost_diver
- effects revive
- effects spraypond
- game npc_shop
- ui-core draw
- ui-component skill_tree_window
- game movement
- tests qa_grf_build_adversarial
- effects body_buff
- effects animated_texture_billboard
- effects body_tint
- effects bottom_volcano
- effects electric
- effects hit2
- src browser
- ui-component hot_reload
- effects opt3
- game guild
- effects cartrevolution
- effects magic_bolt
- effects orbit_burst
- game item_resource_table
- network sender
- effects effect_queue
- effects grandcross
- effects hitdark
- effects napalmbeat
- effects volcano
- effects status_buff
- formats flat_map
- effects cone
- effects fireball
- effects sparkle_column
- effects stin
- game ailment
- resources src
- ui-component login_server_list_window
- ui-component server_list_window
- client guild
- client inventory
- .github ci
- effects body_tint
- effects bottom_vertical
- effects spherewind
- effects defender
- effects peong
- effects tripleattack
- effects yufitel_hit
- renderer src
- ui-component item_info_window
- effects multibody
- effects chookgi
- effects ghost
- effects gravitation
- effects light_sphere
- effects super_angel
- effects warp
- ui-component chat_room_member_window
- formats grf
- effects flowercast
- effects soul_breaker
- src sprite_viewer
- effects bubble_drop
- effects casting_ring
- effects gumgang2
- effects sightrasher
- game trade
- ui-component hotkey_config_window
- ui-component quest_tracker
- src tables
- effects begin_asura
- effects earthspike
- effects grimtooth
- effects mappillar
- effects sakura
- effects sight
- effects yupitel
- renderer global_uniforms
- ui-component dialog_container
- ui-core windows
- game quest
- client party
- effects cartter
- effects colorpaper
- effects grimtooth_atk
- effects guard
- effects kouenka
- effects sandwind
- effects storm_kick
- effects turnundead
- effects sfx
- ui-component context_menu
- ui-component hud_menu
- src gif_export
- src grf_build
- client companion
- game pk_rank
- effects heal
- effects heavensdrive
- effects providence
- effects soullink
- effects waterball2
- ui-component status_icon_bar
- rendering-viewer-hot src
- client chat
- effects linelink
- effects hit5_6
- effects wind
- formats lub
- game hotkey
- game server_time
- renderer grid_selector
- ui-core theme
- src controls
- client marriage
- ui-component graphic_options
- client animation
- client window_events
- audio manager
- asset-names src
- effects agiup
- effects bottom_hermode
- effects forest_light
- effects teleportation
- formats lua_table
- ui-component storage_password_window
- game mail
- client production
- effects firesplashhit
- effects black_devil
- effects damage_number_effect
- effects bottom_box
- effects glasswall2
- effects lockon
- effects thunderstorm2
- effects factory
- game npc_dialog
- renderer str_pipeline
- ui-core text_input
- effects barrier
- effects coldhit
- effects firstaid
- effects floor_aura
- effects glasswall
- game keybinding
- game skill
- renderer font_atlas
- effects icewall
- effects callzone
- effects dragonsmoke
- effects saintwing
- effects squarebody
- game accessory_table
- formats model
- formats mixcrypt
- renderer rsm_anim
- game keybinding
- game builtin_maps
- client skill
- effects bottom_light
- formats lub
- renderer queue
- client chat
- game pet
- game event
- effects bottom_out
- effects portal_wind
- effects tarot_card
- effects texture_falling
- game show_digit
- ui-component hotkey_bar
- game cast_scope
- client window_events
- game sound
- game character
- audio mixer
- effects bottom_landprotector
- effects peong_up
- effects waterball
- formats spr
- game banner
- game damage_number
- game scheduled_hit
- renderer screen_distortion
- ui-component char_create_window
- src controls
- game day_night
- client production
- ai engine
- effects jumpbody
- effects cloud_projectile
- effects fireivy
- effects quakebody
- formats gr2
- renderer graffiti
- game skill
- client companion
- ui-core context
- effects cloud_projectile
- effects ground_sample
- effects slash
- game entity
- game effects
- game level_aura
- game floor_item
- ui-component colors
- effect-viewer-hot Cargo
- ui-core state
- game star_gladiator
- audio decode
- game monster_info
- effects particle_up
- effects particle_up
- effects spinedbody
- effects temp_result
- game chat_command
- game damage_number
- renderer ground_proxy
- renderer ui_renderer
- ui-component equipment_window
- ui-component hotkey_bar
- ui-component vending_setup_window
- game arrow
- network connection
- ai engine
- asset-names romanize
- effects effect_queue
- effects heal
- game map_position_table
- game entity
- ui-component login_window
- ui-component head_board
- ui-component warp_list_window
- game emotion
- game gm
- client game_state
- client movement
- effects venomdust2
- asset-names dictionary
- effects begin_asura
- effects heal
- effects slash
- effects warp_zone
- effects radial_emitter
- network connection
- ui-component account
- ui-component character_info_window
- game poptip
- client sprite
- ui-core wayland
- formats lub
- game cooldown
- game damage_number
- game map_cloud_table
- game msg_string_table
- ui-component quest_tracker
- ui-component character_info_window
- ui-component shortcut_list_window
- renderer device
- game mob_info
- effects portal_wind
- effects warp_zone
- game quest_display_table
- game skill_tree_table
- game item
- ui-component hotkey_bar
- client mail
- audio attenuation
- internal asset-naming
- effects buckets
- effects coldhit
- effects spr_aliases
- game chat_command
- game entity
- game minimap_mark
- renderer world_quad
- src controls
- src stress
- profiling debug
- client config
- game event
- client pet
- formats imf
- internal rendering
- internal architecture
- internal packets
- src shader_watcher
- resources normalize_props
- effects venomdust2
- formats fog_table
- formats gat
- game pet
- game ambient
- ui-component hot_reload
- client trade
- game cursor
- effects portal_wind
- game item_description_table
- game skill_use_level_table
- game pet
- game pet
- profiling src
- ui-component char_create_window
- ui-core key_layout
- src tables
- src viewer
- game boss_info
- Features
- audio bgm_retry
- game repeat
- game status_icon
- renderer holder
- game gr2_animation
- client config
- profiling debug
- game ailment
- ai tactics
- effects magic_bolt
- effects magic_bolt
- effects slash
- formats damage_number
- game chat_room
- game skill_name_table
- game doridori
- profiling server
- renderer sphere
- client friends
- client movement
- configuration
- internal companion-ai
- effects body_tint
- effects spec
- formats pettalk
- renderer cylinder
- renderer frustum
- renderer line_strip
- renderer quad_horn
- ui-component character_info_window
- ui-component quest_tracker
- client sound
- audio mixer
- effects storm_kick
- game book
- game progress_bar
- network connection
- renderer texture3d
- renderer fps
- game event
- internal gr2-decoding
- effects consumable_effects
- effects begin_asura
- game pet_tables
- game banner
- game event
- client npc
- game skill
- client floor_item
- effects cloud_projectile
- effects stin
- effects warp_zone
- game graffiti
- game minimap_mark
- src effect_viewer
- src rsw_viewer
- client game_updates
- effects warp_zone
- game chat_command
- game bgm_table
- network connection
- src effect_viewer
- client adoption
- client character
- client items
- effects coldhit
- effects magic_bolt
- effects warp_zone
- network handler
- scripts check-fmt
- scripts test-check-fmt
- ui-component hot_reload
- ui-component hot_reload
- run
- effect-viewer-dev
- rendering-viewer-dev
- rsw-viewer-dev
- ui-component-dev
- viewer-dev

## God Nodes (most connected - your core abstractions)
1. `GameEvent` - 750 edges
2. `WidgetId` - 680 edges
3. `EffectRenderCtx` - 532 edges
4. `EffectDrawList` - 461 edges
5. `EffectStatus` - 454 edges
6. `EffectUpdateCtx` - 427 edges
7. `Effect` - 399 edges
8. `UiFrame` - 355 edges
9. `EffectPrimitiveDraw` - 331 edges
10. `BuildCtx` - 242 edges

## Surprising Connections (you probably didn't know these)
- `req_wear_equip_ack_parses_pre_20101123_layout()` --calls--> `dispatch_packet()`  [INFERRED]
  tools/packet_audit/packet_version_regression.rs → lib/network/src/handler.rs
- `account_flow_escape_on_login_returns_to_server_select()` --calls--> `test_frame()`  [INFERRED]
  client/src/events/login.rs → lib/ui-core/src/test_support.rs
- `item_granted_skill_arms_its_own_target_class_and_range()` --calls--> `skill_target_class()`  [INFERRED]
  client/src/game_state.rs → lib/game/src/targeting.rs
- `target_cursor_clips()` --calls--> `build_clip_quad()`  [INFERRED]
  client/src/sprite/cursor.rs → lib/renderer/src/sprite.rs
- `ESC_WINDOW_NAMES` --references--> `WidgetId`  [EXTRACTED]
  client/src/ui/escape.rs → lib/ui-core/src/frame.rs

## Import Cycles
- 1-file cycle: `lib/renderer/src/effect_sprite.rs -> lib/renderer/src/effect_sprite.rs`
- 1-file cycle: `lib/renderer/src/effect/str_pipeline.rs -> lib/renderer/src/effect/str_pipeline.rs`
- 1-file cycle: `lib/ui-component/src/game/homun_window.rs -> lib/ui-component/src/game/homun_window.rs`
- 1-file cycle: `lib/ui-component/src/game/mercenary_window.rs -> lib/ui-component/src/game/mercenary_window.rs`
- 1-file cycle: `lib/renderer/src/texture.rs -> lib/renderer/src/texture.rs`
- 2-file cycle: `lib/game/src/entity.rs -> lib/game/src/sprite_path.rs -> lib/game/src/entity.rs`
- 2-file cycle: `lib/game/src/cursor.rs -> lib/game/src/lib.rs -> lib/game/src/cursor.rs`
- 2-file cycle: `lib/game/src/cursor.rs -> lib/game/src/targeting.rs -> lib/game/src/cursor.rs`
- 2-file cycle: `lib/renderer/src/camera.rs -> lib/renderer/src/lib.rs -> lib/renderer/src/camera.rs`
- 2-file cycle: `lib/network/src/helpers.rs -> lib/network/src/lib.rs -> lib/network/src/helpers.rs`
- 2-file cycle: `lib/network/src/lib.rs -> lib/network/src/sender.rs -> lib/network/src/lib.rs`
- 2-file cycle: `lib/game/src/ailment.rs -> lib/game/src/entity.rs -> lib/game/src/ailment.rs`
- 2-file cycle: `lib/effects/src/effect_queue.rs -> lib/effects/src/lib.rs -> lib/effects/src/effect_queue.rs`
- 2-file cycle: `lib/formats/src/grf.rs -> tools/src/grf_audit/mod.rs -> lib/formats/src/grf.rs`
- 2-file cycle: `lib/game/src/autocounter.rs -> lib/game/src/entity_collection.rs -> lib/game/src/autocounter.rs`
- 2-file cycle: `lib/renderer/src/lib.rs -> lib/renderer/src/model.rs -> lib/renderer/src/lib.rs`
- 2-file cycle: `lib/renderer/src/lib.rs -> lib/renderer/src/sprite.rs -> lib/renderer/src/lib.rs`
- 2-file cycle: `lib/renderer/src/lib.rs -> lib/renderer/src/texture.rs -> lib/renderer/src/lib.rs`
- 2-file cycle: `lib/renderer/src/lib.rs -> lib/renderer/src/water.rs -> lib/renderer/src/lib.rs`
- 2-file cycle: `lib/game/src/data_table/mod.rs -> lib/game/src/data_table/msg_string_table.rs -> lib/game/src/data_table/mod.rs`

## Hyperedges (group relationships)
- **GameEvent round trip across threads** — docs_internal_architecture_network_thread_and_gamechannel_bridge, docs_internal_architecture_dispatch_packet_decode_to_gameevent, docs_internal_architecture_gameevent_vocabulary, docs_internal_architecture_frame_loop_order, docs_internal_architecture_in_game_ui_controller_build_in_game_ui [EXTRACTED 1.00]
- **GR2 decode stages** — docs_internal_gr2_decoding_gr2_container_and_pointer_fix_ups, docs_internal_gr2_decoding_oodle0_section_decompressor, docs_internal_gr2_decoding_shared_range_coder, docs_internal_gr2_decoding_bink_wavelet_texture_codec, docs_internal_gr2_decoding_type_tree_interpreter_gr2file [EXTRACTED 1.00]
- **Effect draw path** — docs_internal_rendering_effect_build_batch_dispatch_path, docs_internal_rendering_effectprimitiveregistry, docs_internal_rendering_blend_buckets_and_depth_model, docs_internal_rendering_body_silhouette_occlusion_stamp [EXTRACTED 1.00]

## Communities (547 total, 60 thin omitted)

### Community 0 - "game GameEvent definitions"
Cohesion: 0.00
Nodes (436): GameEvent, AccessibleMapsReceived, AccountNameReceived, Acknowledged, ActionFailure, AdoptionMessage, AdoptionRequested, AfterCastDelay (+428 more)

### Community 1 - "ui-core frame and widget ids"
Cohesion: 0.01
Nodes (335): BTN_BOTTOM, CONNECT_BTN, CONNECT_BTN_RIGHT, CONNECT_ID, EXIT_BTN, EXIT_BTN_RIGHT, EXIT_ID, FALLBACK_BTN_H (+327 more)

### Community 2 - "ui-component window traits"
Cohesion: 0.01
Nodes (286): BOOK_WINDOW_ID, CLOSE_BTN_ID, CLOSE_OFF_TEX, CLOSE_ON_TEX, CLOSE_SIZE, FOOTER_H, NAV_BTN_H, NAV_BTN_W (+278 more)

### Community 3 - "ui-component-hot window registry"
Cohesion: 0.01
Nodes (158): Companions, TOKEN_OF_SIEGFRIED, a_modal_awaiting_ok_keeps_enter_from_the_chat_line(), a_pending_cast_swallows_the_press_before_any_window(), an_excluded_window_is_skipped_and_the_next_one_closes(), CHAT_BLUR_GUARD_SECS, each_press_closes_only_the_front_most_window(), ESC_WINDOW_NAMES (+150 more)

### Community 4 - "ui-component draw helpers"
Cohesion: 0.02
Nodes (82): run_transient_dialog(), format_skill_display_name(), fit_text(), push_border(), push_color_quad(), build_rows(), CompanionAiConfigWindow, FieldSpec (+74 more)

### Community 5 - "ui-component inventory and storage"
Cohesion: 0.01
Nodes (170): Character, .PERMANENT_STATUS_TICK, CHAT_CLOSE_TEX, CHAT_OPEN_TEX, count_suffix(), draw_board(), icon_and_count_suffix_follow_room_type(), icon_texture() (+162 more)

### Community 6 - "ui-component menu buttons"
Cohesion: 0.01
Nodes (156): CLOSE_BTN, CLOSE_BTN_ID, CLOSE_OFF_TEX, CLOSE_ON_TEX, FOOTER_CLOSE_BTN_ID, FOOTER_H, HomunSkillWindow, ICON_SIZE (+148 more)

### Community 7 - "ui-component chat window and tests"
Cohesion: 0.02
Nodes (131): add_message_stores_and_trims(), blank_input_sends_nothing(), bubble_centers(), BUBBLE_GAP, BUBBLE_SIZE, BUBBLE_TEX, CHANNEL_BTN_ID, channel_bubble_sets_send_channel() (+123 more)

### Community 8 - "network packet handler"
Cohesion: 0.02
Nodes (130): a_skill_list_packet_lands_in_the_skill_list_and_renders_its_table_name(), a_walking_actor_entering_sight_carries_its_opt3_buffs(), assert_char_list(), autospell_list_reads_every_int32_slot(), BROADCAST_BLUE, BROADCAST_YELLOW, build_char_ping_packet_contains_account_id(), build_request_time_packet_contains_client_time() (+122 more)

### Community 9 - "game entity state"
Cohesion: 0.03
Nodes (79): a_caster_turns_to_its_target_every_34_frame_units(), a_held_stance_ends_its_state_when_the_hold_expires_with_nothing_stale_after(), a_locally_timed_channel_counts_down_to_the_combat_stance(), a_multi_hit_replay_restarts_the_swing_parked_on_its_last_frame(), a_new_cast_rewinds_the_skill_group_left_on_its_last_frame(), a_second_attack_swing_ends_standing_not_in_the_combat_stance(), a_stand_motion_skill_does_not_latch_the_actor_in_skill_exec(), a_swing_ends_on_its_animation_with_a_sprite_and_on_the_timer_without() (+71 more)

### Community 10 - "network packet sender"
Cohesion: 0.04
Nodes (127): production_cz_builders_round_trip(), storage_send_packets_use_20120307_shuffled_ids(), adopt_reply_round_trips_through_parser(), build_account_name_packet(), build_ack_add_friend_packet(), build_ack_exchange_item_packet(), build_active_quest_packet(), build_add_exchange_item_packet() (+119 more)

### Community 11 - "game sprite paths"
Cohesion: 0.03
Nodes (128): baby_body_scale(), baby_class_resolves_to_base_job_sprite_and_rides(), baby_scale_splits_by_class_tier(), base_job(), body_palette_path(), body_palette_path_formats_correctly(), body_sprite_path(), clamp_head_id() (+120 more)

### Community 12 - "effects casting visuals"
Cohesion: 0.03
Nodes (92): BlendKind, Additive, Alpha, AlphaGamma, Multiply, Raw, AuraBladeEffect, CONFIG (+84 more)

### Community 13 - "effects skill visuals"
Cohesion: 0.02
Nodes (102): BashEffect, ctx(), dies_after_duration(), DURATION_FRAMES, FRAMES_PER_SECOND, halo_discs_plus_twenty_spike_billboards_at_spawn(), HALO_FADE_IN_FRAMES, HALO_FADE_OUT_AT (+94 more)

### Community 14 - "renderer effect draw queue"
Cohesion: 0.05
Nodes (50): EffectDrawList, ADDITIVE_BLEND, build_pipeline(), effect_pipeline_layout(), PipelineOpts, prepare_cylinder_records(), prepare_frustum_records(), FullscreenOverlayRenderer (+42 more)

### Community 15 - "tools effect viewer hot reload"
Cohesion: 0.03
Nodes (78): ACTION_CLOSE_INFO_PANEL, ACTION_END, ACTION_FOV_NARROWER, ACTION_FOV_WIDER, ACTION_HOME, ACTION_NEXT_EFFECT, ACTION_NEXT_FILTER, ACTION_PAGE_DOWN (+70 more)

### Community 16 - "tools effect viewer"
Cohesion: 0.03
Nodes (69): SpawnStatus, CustomNotImpl, Noop, NoSpec, Rendering, StrFileMissing, ACTION_CLOSE_INFO_PANEL, ACTION_END (+61 more)

### Community 17 - "renderer effect holder"
Cohesion: 0.05
Nodes (58): Attach, Entity, Link, Projectile, Trail, WorldPos, AfterimageSnapshot, attach_to_anchor() (+50 more)

### Community 18 - "renderer sprites"
Cohesion: 0.05
Nodes (56): SpriteCaches, CartVisual, SpriteFrame, apply_edge_jitter(), apply_tint_alpha(), batches_bbox(), body_copy_margin_outlines_each_clip_by_the_same_pixels(), BodyChannels (+48 more)

### Community 19 - "effects skill units"
Cohesion: 0.03
Nodes (91): effect_texture_path(), effect_texture_paths(), effect_texture_paths_returns_unique_names(), texture_wraps(), the_rotated_ground_grid_texture_is_preloaded_clamped(), is_attackable_skill_unit(), only_icewall_blastmine_and_claymore_take_a_plain_attack(), representative_units_map_and_unknowns_are_none() (+83 more)

### Community 20 - "effects skill mapping"
Cohesion: 0.06
Nodes (68): heal_effect_for_amount(), is_trail_effect(), ARROW_SPRITE, CLAMPED_TEXTURES, effect_spr_paths(), effect_spr_paths_cover_spr_def_effects(), SPRITES, a_skill_marker_stacks_on_top_of_the_generic_spark() (+60 more)

### Community 21 - "game inventory and items"
Cohesion: 0.05
Nodes (24): ammunition_equip_stays_visible(), cart_inventory_stacks_filters_and_tracks_totals(), CartData, created_item_from_the_inventory_list_keeps_its_maker(), equipment_item_to_item(), EquipmentItemData, equipped_in_slot_lookup(), full_itemlist_resend_replaces_instead_of_accumulating() (+16 more)

### Community 22 - "game party and party HUD"
Cohesion: 0.05
Nodes (66): Friend, friend(), friend_list_add_update_state_remove(), FriendList, drop_hp_off_map_accepts_empty_party(), drop_hp_off_map_ignores_map_name_case_and_suffix(), drop_hp_off_map_keeps_hp_only_for_members_on_local_map(), drop_hp_off_map_leaves_position_and_online_state() (+58 more)

### Community 23 - "tools GRF audit"
Cohesion: 0.04
Nodes (49): indoor_table(), INDOOR_TABLE, Args, main(), mb(), parse_args(), USAGE, Args (+41 more)

### Community 24 - "effects render context"
Cohesion: 0.03
Nodes (64): EffectRenderCtx, CURSE_TEXTURE, CurseattackEffect, DEG_PER_FRAME, DURATION_S, FRAMES_PER_SECOND, HALF_SIZE, HEAD_OFFSET (+56 more)

### Community 25 - "ui-component chat room and dropdown"
Cohesion: 0.03
Nodes (50): BODY_ROWS, CANCEL_BTN, CANCEL_ID, CHAT_ROOM_CREATE_WINDOW_ID, ChatRoomCreateWindow, CLOSE_BTN_ID, CLOSE_BTN_SIZE, CLOSE_OFF_TEX (+42 more)

### Community 26 - "renderer camera"
Cohesion: 0.04
Nodes (61): ANGLE_BIG_DEG, ANGLE_BIG_DIVISOR, ANGLE_SMALL_DEG, ANGLE_SMALL_DIVISOR, BYPASS_MIN_DISTANCE, Camera, camera_eye_at_default_is_above_and_behind_target(), camera_uniform_matches_matrices() (+53 more)

### Community 27 - "formats GRF and sprite loading"
Cohesion: 0.05
Nodes (47): App, data_dir_key(), DataDirIndex, GrfArchive, index_dir(), ImfLayerOrder, SpriteData, NameTable (+39 more)

### Community 28 - "ui-component homunculus and mercenary"
Cohesion: 0.02
Nodes (64): AI_BTN_ID, BAR_H, BASELINE, BG_TEX, CLOSE_BTN_ID, CLOSE_OFF_TEX, CLOSE_ON_TEX, DEL_BTN (+56 more)

### Community 29 - "client app and scenes"
Cohesion: 0.03
Nodes (31): CREATE_PREVIEW_GID, InputState, App, FRAME_INTERVAL, GameChannel, main(), pick_account_background(), FLOOR_ITEM_SHADOW_SCALE (+23 more)

### Community 30 - "ai engine"
Cohesion: 0.08
Nodes (16): AiContext, AiIntent, Attack, EmergencyDisconnect, MoveTo, MoveToOwner, SkillGround, SkillObject (+8 more)

### Community 31 - "ui-component basic_info_window"
Cohesion: 0.04
Nodes (70): a_hidden_frame_emits_nothing_and_takes_no_pointer(), a_window_covering_the_portrait_takes_the_click(), BADGE_CX, BADGE_CY, BADGE_RADIUS, BAR_H, BASIC_INFO_WINDOW_ID, BasicInfoWindow (+62 more)

### Community 32 - "ui-component char_create_window"
Cohesion: 0.02
Nodes (81): ARROW_H, ARROW_L_BTN, ARROW_L_TEXTURE, ARROW_R_BTN, ARROW_R_TEXTURE, ARROW_UP_BTN, ARROW_UP_TEXTURE, ARROW_W (+73 more)

### Community 33 - "ai engine"
Cohesion: 0.06
Nodes (71): aggresses_default_tactic_monster_then_attacks_gated_by_aspd(), amistr_castles_when_owner_is_mobbed(), ATTACK_SKILL_RETRY_LIMIT, AVOID_CLASSES, buff_duration_ms(), CHASE_GIVEUP_LIMIT, dance_attack_circles_the_enemy_while_meleeing(), DEFAULT_ATTACK_DELAY_MS (+63 more)

### Community 34 - "ui-component quest_window"
Cohesion: 0.03
Nodes (49): BORDER, CLOSE_BTN, CLOSE_BTN_ID, CLOSE_BTN_SIZE, CLOSE_OFF_TEX, CLOSE_ON_TEX, DESC_W, DETAIL_BG_TEX (+41 more)

### Community 35 - "ui-component minimap_window"
Cohesion: 0.04
Nodes (60): ARROW_SIZE, BELOW_STRIP, BTN_ZOOM_IN, BTN_ZOOM_OUT, build(), build_at(), Built, display_map_name() (+52 more)

### Community 36 - "formats model"
Cohesion: 0.08
Nodes (55): f32_field(), Field, find(), Gr2Animation, Gr2Bone, Gr2File, Gr2Material, Gr2Mesh (+47 more)

### Community 37 - "client overlay"
Cohesion: 0.06
Nodes (40): App, App, BAR_LOW_RATIO, bold_text(), bold_width(), build_outlined_bold_text(), build_outlined_text(), chat_room_board_rect() (+32 more)

### Community 38 - "renderer ground"
Cohesion: 0.06
Nodes (52): GndFile, GndSurface, Lightmap, a_cell_raised_above_the_terrain_is_not_tinted(), ActorLightmap, CELL_STRIDE, DARK_SHADOW, gat_cell_on_ground() (+44 more)

### Community 39 - "renderer model"
Cohesion: 0.08
Nodes (49): PosKeyframe, RsmFile, RsmNode, ScaleKeyframe, AnimatedInstance, AnimatedModel, AnimatedModelRenderer, AnimatedModelVertex (+41 more)

### Community 40 - "ui-component levelup_notification_window"
Cohesion: 0.04
Nodes (39): DISPLAY_DURATION, empty_notification_no_draws(), expires_after_duration(), FADE_OUT_DURATION, ICON_SIZE, ItemPickupNotification, PADDING, PickupEntry (+31 more)

### Community 41 - "grf-editor preview"
Cohesion: 0.05
Nodes (40): BOX, CELL_H, cell_ui(), CELL_W, Gallery, image_thumbnail(), Kind, kind() (+32 more)

### Community 42 - "effects effect_trait"
Cohesion: 0.04
Nodes (35): BodyAction, BodyCopy, BodyGlow, Effect, AsuraBodyEffect, blooms_additive_white_copies_then_dies(), COPIES, END_FRAME (+27 more)

### Community 43 - "ui-component char_select_window"
Cohesion: 0.03
Nodes (70): ARROW_H, ARROW_L_BTN, ARROW_L_ID, ARROW_L_TEXTURE, ARROW_R_BTN, ARROW_R_ID, ARROW_R_TEXTURE, ARROW_W (+62 more)

### Community 44 - "ui-component npc_shop"
Cohesion: 0.04
Nodes (54): action_button_works_with_another_window_raised_behind(), BASKET_BASE_ID, basket_row_drag_or_double_click_asks_how_many_unless_drag_all(), buy_qty_popup_starts_empty(), BUY_SELL_BTN_ID, CANCEL_BTN_ID, CANCEL_BTN_TEX, CHECK_BOTTOM (+46 more)

### Community 45 - "src rsw_viewer"
Cohesion: 0.06
Nodes (30): ambient_effect_assets(), App, Args, CameraView, dylib_mtime(), find_dylib(), FRAME_INTERVAL, HotBuildOverlayFn (+22 more)

### Community 46 - "client config"
Cohesion: 0.05
Nodes (43): accessibility_bars_default_to_todays_look_and_parse_hex(), BASE_FONT_PX_HEIGHT, camera_config_missing_in_old_file_defaults(), camera_config_never_writes_nan_that_breaks_config(), camera_config_partial_fields_keep_defaults(), camera_config_round_trips_through_json(), camera_view_config_converts_degrees_and_back(), camera_view_config_non_finite_falls_back_per_field() (+35 more)

### Community 47 - "client game_state"
Cohesion: 0.05
Nodes (44): WindowStateEntry, a_player_who_is_not_casting_is_never_pinned(), arm_confirm_dispatches_on_accept_and_clears_on_refuse(), attackable_unit_at(), auto_refuse_skips_dialog_and_normal_path_opens_it(), casting_player(), closed_skill_window_persists_and_restores_closed(), CombatState (+36 more)

### Community 48 - "effects overthrust"
Cohesion: 0.04
Nodes (60): EffectPrimitiveDraw, AuraQuad, Billboard, BillboardDepthAnchored, BillboardDisc, BillboardFlash, BillboardRing, BillboardSpriteDisc (+52 more)

### Community 49 - "effects cast_circle"
Cohesion: 0.05
Nodes (57): Appearance, appearance(), BEGINSPELL2, BEGINSPELL3, BEGINSPELL4, BEGINSPELL5, BEGINSPELL7, BEGINSPELL8 (+49 more)

### Community 50 - "renderer registry"
Cohesion: 0.06
Nodes (25): EffectDispatcher, INITIAL_INDEX_CAPACITY, INITIAL_VERTEX_CAPACITY, pipeline_for(), GroundDiscRenderer, BlendBucket, Additive, AdditiveNoDepth (+17 more)

### Community 51 - "formats bink"
Cohesion: 0.06
Nodes (47): ac_band(), Band, BandModels, color_transform_clamps_and_defaults_alpha(), color_transform_matches_reference_pixel(), color_transform_rgba(), dc_band(), decode() (+39 more)

### Community 52 - "renderer sprite_projection"
Cohesion: 0.06
Nodes (43): a_cliff_face_captures_the_pointer_instead_of_the_floor_it_hides(), boundary_t(), camera_over(), clip_to_grid(), each_stair_tread_picks_the_cell_under_the_cursor(), flat_ground_cell(), GAT_DIM, hovered_cell() (+35 more)

### Community 53 - "ui-component vending_shop_window"
Cohesion: 0.04
Nodes (40): VendorItem, MyShopRow, MyShopWindow, BUY_BTN, BUY_ID, CANCEL_BTN, CANCEL_ID, FALLBACK_BTN_H (+32 more)

### Community 54 - "ui-component mailbox_window"
Cohesion: 0.04
Nodes (45): AMOUNT_DIALOG_ID, BG_COMPOSE_TEX, BG_INBOX_TEX, BODY_INPUT_ID, BTN_COL_W, CANCEL_BTN, CANCEL_BTN_ID, clicking_title_row_opens_that_mail() (+37 more)

### Community 55 - "effects spearbmr"
Cohesion: 0.05
Nodes (51): aim_backward(), EffectUpdateCtx, ANIM_FRAMES_PER_MOTION, BanjjakiiEffect, ctx(), dies_after_duration(), DURATION_FRAMES, emits_one_sparkle_sprite_with_motion_advancing() (+43 more)

### Community 56 - "ui-component guild_window"
Cohesion: 0.03
Nodes (61): EMBLEM_SCROLL, APPLY_BTN, BORDER, CLOSE_BTN_ID, CLOSE_BTN_SIZE, CLOSE_OFF_TEX, CLOSE_ON_TEX, CONTENT_H (+53 more)

### Community 57 - "ui-component char_select_window"
Cohesion: 0.09
Nodes (41): CharacterInfo, arrow_keys_move_selection_across_cells(), big_ctx(), build_with_click(), build_with_keys(), cancel_failure_keeps_lock_and_allows_retry(), cancel_result_for_unknown_gid_is_ignored(), cancel_success_unlocks_character() (+33 more)

### Community 58 - "formats rsw"
Cohesion: 0.07
Nodes (42): build_gat_bytes(), parse_2x2_gat_and_check_walkability_and_height(), build_gnd_header(), GndCell, parse_v1_6_uses_i16_surface_indices(), parse_v1_7_uses_i32_surface_indices(), apply_magenta_transparency(), Mat3 (+34 more)

### Community 59 - "formats act"
Cohesion: 0.07
Nodes (32): ActFile, Action, action_index_combines_action_direction_and_camera(), AnchorPoint, atk_keyframe_index(), atk_keyframe_prefers_atk_event_then_falls_back(), attachment_offset(), attack_swing_lasts_exactly_its_reported_duration() (+24 more)

### Community 60 - "ui-component npc_dialog"
Cohesion: 0.04
Nodes (51): BTN_BOTTOM, BTN_FIRST_RIGHT, BTN_SPACING, BUY_BTN, BUY_BTN_ID, CANCEL_BTN, CANCEL_BTN_ID, CLOSE_BTN (+43 more)

### Community 61 - "renderer gr2_model"
Cohesion: 0.07
Nodes (28): a_load_outlived_by_its_map_is_dropped(), Done, FLAG, Gr2LoadedAsset, Gr2Loader, Job, load_gr2_asset(), one_job_per_model_fans_out_to_every_waiter() (+20 more)

### Community 62 - "game entity_collection"
Cohesion: 0.11
Nodes (25): a_stealthed_actor_neither_keeps_nor_gains_a_balloon(), action_failure_resets_player_only(), autocounter_channel_freezes_caster_facing_the_enemy(), direction_and_name_and_emotion(), EntityCollection, GROUND_SKILL_EXEC_SECS, guild_changed_sets_emblem_and_clears_tag_on_leave(), insert_get_remove_and_player() (+17 more)

### Community 63 - "effects throw_item"
Cohesion: 0.06
Nodes (43): billboards(), coin_throw(), default_throw(), FPS, FRAME_DT, HAND_Y, LAND_FADE_PER_FRAME, lands_and_dies() (+35 more)

### Community 64 - "grf-editor app"
Cohesion: 0.07
Nodes (27): GrfFileInfo, DEFAULT_VOLUME, GrfEditorApp, LoadedGrf, arrow_navigation_moves_clamps_and_starts(), compute_visible_files(), filter_by_directory(), filter_by_search() (+19 more)

### Community 65 - "effects big_portal"
Cohesion: 0.06
Nodes (42): EffectStatus, Dead, Running, BigPortalEffect, draws(), emits_three_violet_rings_and_four_halo_cones(), FPS, persistent_variant_outlives_the_finite_one() (+34 more)

### Community 66 - "effects hit_line"
Cohesion: 0.06
Nodes (40): BodyTint, BOUNCE_RADIUS, BOUNCE_SEGMENTS, bounce_streaks_hop_outward_with_warm_tint_and_die(), BounceStreak, BounceTint, RedTail, Warm (+32 more)

### Community 67 - "effects energy_drain"
Cohesion: 0.06
Nodes (45): ANIM_SPEED, BLOOD_DRAIN, BodyRecolor, Chan, Fixed, Rand, colours_and_sizes_match_the_original_ranges(), DELTA_POS2_Y (+37 more)

### Community 68 - "effects ready_portal"
Cohesion: 0.05
Nodes (46): ctx(), CYL_FADE_IN_FRAMES, CYL_INNER_HEIGHT, CYL_INNER_RADIUS, CYL_INNER_SPIN_DEG_PER_FRAME, CYL_MAX_ALPHA, CYL_OUTER_HEIGHT, CYL_OUTER_RADIUS (+38 more)

### Community 69 - "game gr2_model"
Cohesion: 0.07
Nodes (33): Gr2Curve, animation_file_path(), AnimationClip, BindTransform, bone_type_and_paths_from_name_table_entries(), bone_type_from_name(), clip(), deboor2() (+25 more)

### Community 70 - "effects attack_energy"
Cohesion: 0.06
Nodes (38): ATTACKENERGY2_DURATION_MS, attackenergy2_rings_expand_as_height1_grows(), AttackEnergy2Effect, ATTACKENERGY_DURATION_MS, attackenergy_emits_dome_plus_four_comet_ribbons(), AttackEnergyEffect, COMET_DISTANCE, COMET_HEIGHT0 (+30 more)

### Community 71 - "effects portal2"
Cohesion: 0.06
Nodes (45): ctx(), draws(), FRAMES_PER_SECOND, HEAL_ALPHA_DECAY_PER_FRAME, HEAL_ALPHA_FADE_TRIGGER, HEAL_ALPHA_RAMP_CAP, HEAL_ALPHA_RAMP_FRAMES, HEAL_ALPHA_RAMP_PER_FRAME (+37 more)

### Community 72 - "game damage_number"
Cohesion: 0.04
Nodes (55): a_critical_reads_white_and_is_marked_by_its_plate_alone(), a_double_attack_reads_like_a_skill_combo_not_like_plain_damage(), a_recovery_number_climbs_and_shrinks_on_its_own_curve(), a_spinning_target_throws_its_numbers_to_alternating_sides(), ARC_BIAS, ARC_FEEDBACK, AVG_PIXEL_RATIO_PER_PIXEL, combo_has_no_lateral_drift() (+47 more)

### Community 73 - "src app"
Cohesion: 0.07
Nodes (11): MapData, App, Args, build_character_batches(), build_effect_list(), compute_world_anchor(), format_effect_label(), FRAME_INTERVAL (+3 more)

### Community 74 - "effects chemical"
Cohesion: 0.07
Nodes (41): camera_right_up(), CENTER_RISE, CHEMICAL2, chemical2_launches_at_frame_40_then_static_band(), CHEMICAL2DASH, CHEMICAL3, chemical3_color(), chemical3_segment_travels_along_aim_toward_target() (+33 more)

### Community 75 - "packet_audit zc_coverage_audit"
Cohesion: 0.08
Nodes (54): build_reference(), camel_to_snake_upper(), canon_id(), classify(), clif_layout_len(), const_val(), consumed_family_set(), CONSUMED_ZC (+46 more)

### Community 76 - "effects gumgang"
Cohesion: 0.06
Nodes (46): alpha_at(), ALPHA_DIVISOR, billboard(), BLUE_SINGLE, BLUE_TRIPLE, COUNTER_INIT, DOUBLE_BLUE, double_family_draws_three_concentric_darkening_layers() (+38 more)

### Community 77 - "client falcon"
Cohesion: 0.05
Nodes (30): App, placeholder_bounds(), App, CART_ACTION_IDLE, CART_ACTION_MOVE, CART_TRAIL_DISTANCE, direction_offset(), App (+22 more)

### Community 78 - "game targeting"
Cohesion: 0.07
Nodes (42): is_inert_actor(), a_supportive_skill_reaches_a_monster_only_while_shift_is_held(), can_attack(), detailed_flags_are_decoded(), EFFECT_STATE_PINK_NAME, EFFECT_STATE_RED_NAME, entity(), GM_TEXT_COLOR (+34 more)

### Community 79 - "effects blitzbeat"
Cohesion: 0.05
Nodes (46): BLITZBEAT_TEXTURE, BlitzbeatEffect, BRAKE_ACCEL, BRAKE_FRAME, BRAKE_SPEED, deterministic_scatter_per_position(), draws(), DURATION_FRAMES (+38 more)

### Community 80 - "grf-editor sprite_preview"
Cohesion: 0.06
Nodes (20): Background, Black, Checkerboard, White, BYTES_PER_PIXEL, CANVAS, Content, Gr2 (+12 more)

### Community 81 - "renderer effect_sprite"
Cohesion: 0.07
Nodes (33): DEPTH_FORMAT, prepare_billboard_records(), compose_effect_frame(), compose_effect_frame_collects_custom_primitive_draws(), EffectFrameInputs, EffectFrameOutputs, alpha_below_one_sixteenth_drops_out_and_full_alpha_survives(), BILLBOARD_DEPTH_BIAS_UNITS (+25 more)

### Community 82 - "ui-component character_info_window"
Cohesion: 0.04
Nodes (53): ATTR_COST_X, ATTR_RAISE_X, ATTR_ROW_H, ATTR_TOP, ATTR_VALUE_X, ATTR_X, Attribute, attributes() (+45 more)

### Community 83 - "tests grf_build"
Cohesion: 0.13
Nodes (47): a_name_stored_twice_builds_one_entry_with_the_last_data(), all_copies_every_entry_under_its_english_name(), allow_collisions_keeps_the_first_entry(), bin(), binary_builds_and_reports_a_summary(), binary_exits_1_when_out_is_a_source(), binary_exits_2_on_collision_and_writes_nothing(), binary_exits_64_on_usage_errors() (+39 more)

### Community 84 - "asset-names english_by_default"
Cohesion: 0.07
Nodes (48): ALLOWLIST, closes_module(), code_has_no_hangul_outside_tests(), enter_test_module(), file_names_are_ascii(), hangul(), HINT, indent_of() (+40 more)

### Community 85 - "src effect_viewer"
Cohesion: 0.07
Nodes (19): is_count_point_effect(), is_link_effect(), App, BatchExport, demo_trail_endpoints(), effect_id_from_u16(), all_effect_ids(), DEFAULT_HIT_COUNT (+11 more)

### Community 86 - "client entity"
Cohesion: 0.07
Nodes (28): app_with_unit(), assert_cell_walk_takes(), ATTACKER, BOSS_AURA_LAYERS, dot_tick_shows_number_without_swing(), efst_anklesnare_roots_entity(), efst_burning_weaken_flags(), efst_expires_on_frame_update_without_off() (+20 more)

### Community 87 - "effects fullscreen_overlay"
Cohesion: 0.07
Nodes (46): BLEEDING, bleeding_emits_wash_and_three_slashes(), bleeding_pulses_up_then_down(), BLIND, blind_darkens_from_a_square_gradient_that_follows_the_actor(), camera_basis(), CENTER_LIFT, cross() (+38 more)

### Community 88 - "effects status_up"
Cohesion: 0.06
Nodes (41): AGI_UP_TEXTURE, ctx(), DECAGILITY, decagility_particles_fall_and_incagidex_is_tinted(), DEX_AGI_UP_TEXTURE, each_variant_uses_its_own_label_texture(), effect_dies_after_parent_plus_particle_lifetime(), FRAMES_PER_SECOND (+33 more)

### Community 89 - "rsw-viewer-hot src"
Cohesion: 0.05
Nodes (41): ACTION_CLOSE_INFO_PANEL, ACTION_CYCLE_OVERLAY_MODE, ACTION_RESET_CAMERA, ACTION_SHOW_CONTROLS, ACTION_SHOW_MAP_INFO, ACTION_TOGGLE_GRID, ACTION_TOGGLE_HOVER, ACTION_TOGGLE_PAUSE (+33 more)

### Community 90 - "src browser"
Cohesion: 0.07
Nodes (34): backspace_widens_filter(), BG_COLOR, BrowserTab, Character, Headgear, Monster, Npc, Other (+26 more)

### Community 91 - "game skill_action"
Cohesion: 0.05
Nodes (45): SpriteActionType, Attack1, Attack2, Attack3, Die, Freeze, Freeze2, Hurt (+37 more)

### Community 92 - "client entity"
Cohesion: 0.08
Nodes (5): App, cart_design_from_option(), cart_design_from_option_maps_each_bit(), falcon_bit_and_sprite_path(), has_falcon()

### Community 93 - "ui-component make_item_window"
Cohesion: 0.05
Nodes (40): is_forge_element_item(), is_forge_material_item(), arrows_move_the_selection_and_enter_walks_both_phases(), builds_both_phases_without_panicking(), CANCEL_BTN, CANCEL_ID, FALLBACK_BTN_H, FALLBACK_BTN_W (+32 more)

### Community 94 - "effects pierce"
Cohesion: 0.06
Nodes (38): BURST_INTERVAL_FRAMES, ctx(), Cylinder, cylinder_aims_along_caster_to_target_direction(), CYLINDER_GROWTH_PER_BURST, CYLINDER_HEIGHT, CYLINDER_INITIAL_INNER, CYLINDER_INITIAL_OUTER (+30 more)

### Community 95 - "effects potion_berserk"
Cohesion: 0.06
Nodes (36): BODY_TINT_RGB, collect(), ctx(), dies_after_full_duration(), FRAMES_PER_SECOND, PARENT_TOTAL_FRAMES, pillar_visible_from_frame_zero_sparks_appear_at_frame_12(), PotionBerserkEffect (+28 more)

### Community 96 - "client combat"
Cohesion: 0.06
Nodes (11): App, EFST_KYRIE, EFST_PARRYING, build_companion_attack_packet(), build_companion_move_packet(), build_companion_move_to_owner_packet(), build_pickup_item_packet(), build_request_move_packet() (+3 more)

### Community 97 - "effects blessing"
Cohesion: 0.06
Nodes (39): AngelParticle, BLESSING_ANIM_TICKS, BLESSING_FRAME_MS, BLESSING_HEIGHT_OFFSET, BLESSING_SIZE, BLESSING_SPAWN_END_FRAME, BLESSING_SPAWN_PERIOD_FRAMES, BLESSING_SPRITE (+31 more)

### Community 98 - "effects bottom_song"
Cohesion: 0.07
Nodes (46): ALPHA_B0, APPLEIDUN, BOB_AMPLITUDE, BOB_SPEED_DEG_PER_FRAME, bottom_song_alpha_fades_in_then_holds(), bottom_song_bob_covers_full_vertical_range_over_a_cycle(), bottom_song_emits_one_corner_radius_billboard(), BottomSongEffect (+38 more)

### Community 99 - "effects table"
Cohesion: 0.09
Nodes (46): effect_str_names(), EffectSpec, Custom, Noop, Spr, SprBurst, Str, SprBodyRecolor (+38 more)

### Community 100 - "game cursor"
Cohesion: 0.08
Nodes (42): action_index_maps_to_cursor_type_value(), build_gat_bytes(), CompanionSkillTarget, Entity, Ground, SkillUnit, cursor_type_for_cell(), cursor_type_for_cell_walkable_and_unwalkable() (+34 more)

### Community 101 - "ui-component item_list_selection_window"
Cohesion: 0.05
Nodes (39): arrow_context_emits_making_arrow_with_item_id(), CANCEL_BTN, CANCEL_ID, DEFAULT_VISIBLE_ROWS, enter_confirms_selected_row_by_context(), escape_sends_cancel_reply_to_unlock_menuskill(), FALLBACK_BTN_H, FALLBACK_BTN_W (+31 more)

### Community 102 - "game tables"
Cohesion: 0.06
Nodes (35): BUTTON, hit_and_job_tables_pick_expected_waves(), job_hit_sound(), LOGIN, REPAIR, skill_cast_begin_sound(), skill_hit_sound(), skill_projectile_sound() (+27 more)

### Community 103 - "effects foot"
Cohesion: 0.07
Nodes (39): QuadPlane, Horizontal, HorizontalYaw, VerticalYaw, alpha_fades_in_then_out_and_effect_dies(), DURATION_SECS, emits_ground_decal_with_variant_texture_above_ground(), FADE_IN_SECS (+31 more)

### Community 104 - "effects endure"
Cohesion: 0.06
Nodes (36): ctx(), dies_after_parent_plus_spike_lifetime(), EndureEffect, fade_in_out(), FRAMES_PER_SECOND, ICON_FADE_IN_FRAMES, ICON_FADE_OUT_AT, ICON_FINAL_SIZE (+28 more)

### Community 105 - "ui-component world_map_window"
Cohesion: 0.06
Nodes (27): a_missing_texture_is_requested_once(), ARROW_SIZE, clicking_a_map_selects_it_and_requests_its_minimap(), CLOSE_BTN_ID, CLOSE_OFF_TEX, CLOSE_ON_TEX, CLOSE_SIZE, CURRENT_MAP_COLOR (+19 more)

### Community 106 - "ui-component hotkey_bar"
Cohesion: 0.05
Nodes (41): BAR_BOTTOM, BAR_X, BOTTOM_MARGIN, CAT_PAW_TEX, CLOSE_BTN_ID, CLOSE_OFF_TEX, CLOSE_ON_TEX, CLOSE_SIZE (+33 more)

### Community 107 - "effects aciddemon"
Cohesion: 0.08
Nodes (40): AcidDemonEffect, CONE_SIDES, cones_follow_the_entity_while_it_moves(), cones_grow_then_alpha_fades_out(), dies_after_total_frames(), emits_four_rotating_purple_cones(), FADE_IN_FRAMES, FADE_OUT_FRAMES (+32 more)

### Community 108 - "game display_name"
Cohesion: 0.12
Nodes (38): CharNameCache, CardNameTable, DataTable, BLACK, build_card_affixes(), color_code(), colored_name_falls_back_to_a_red_placeholder_until_the_smith_is_known(), colored_name_tints_a_known_smith_and_returns_to_the_base_colour() (+30 more)

### Community 109 - "effects pressure"
Cohesion: 0.07
Nodes (40): ctx(), FALL_SPEED, FPS, FRAME_DT, icon(), ICON_ACTIVE_FRAMES, ICON_FADE_IN_PER_FRAME, ICON_FADE_IN_UNTIL (+32 more)

### Community 110 - "ui-component trade_window"
Cohesion: 0.05
Nodes (33): active_trade(), BG_TEX, BOX_TEX, BTN_H, BTN_W, CANCEL_BTN, CANCEL_BTN_ID, COL_W (+25 more)

### Community 111 - "renderer texture"
Cohesion: 0.13
Nodes (26): alpha_coverage(), ALPHA_DISCARD, apply_magenta_transparency(), bmp_24x24(), BORDER_KEY_MAX, create_font_atlas_bind_group(), create_texture_bind_group(), create_texture_bind_group_filtered() (+18 more)

### Community 112 - "ai tactics"
Cohesion: 0.09
Nodes (15): homun_params(), merc_params(), CompanionAiConfig, HomunConfig, MercConfig, default_merc_tactics(), default_pvp_tactics(), default_tactics() (+7 more)

### Community 113 - "src gr2_viewer"
Cohesion: 0.08
Nodes (17): block_on(), DEFAULT_GRF_PATH, main(), parse_args(), ACTION_NAMES, App, apply_emblem_override(), Args (+9 more)

### Community 114 - "effects dome_ring"
Cohesion: 0.06
Nodes (30): draws_of(), FRAMES_PER_SECOND, GI_ARC_DEG, GI_EMITTERS, GI_EXPLOSION_TEXTURE, GI_EXPLOSION_TOTAL_DURATION_MS, GI_FADE_START_FRAME, GI_GROW_FRAMES (+22 more)

### Community 115 - "effects stormgust"
Cohesion: 0.07
Nodes (37): declares_stormgust_str_overlay(), draws(), FINAL_FRAME, FRAMES_PER_SECOND, ICE_TEXTURE, IceSpike, lcg_float(), lcg_next() (+29 more)

### Community 116 - "game item_name_table"
Cohesion: 0.06
Nodes (21): CardIllustrationTable, get_returns_entry(), illustration_path_constructs_correct_grf_path(), TABLE_PATH, card_name_lookup_and_postfix_check(), POSTFIX_PATH, PREFIX_PATH, get_name_or_id_for_dispatches_by_identified() (+13 more)

### Community 117 - "ui-component card_insert_dialog"
Cohesion: 0.05
Nodes (32): BTN_BOTTOM, BTN_FIRST_RIGHT, BTN_SPACING, CANCEL_BTN, CANCEL_BTN_ID, CARD_INSERT_WINDOW_ID, CardInsertDialog, closed_dialog_returns_no_events() (+24 more)

### Community 118 - "effects magnum_break"
Cohesion: 0.07
Nodes (36): CameraShake, alpha_curve(), alpha_fades_in_then_out(), dies_after_duration(), draws(), DURATION_FRAMES, DURATION_S, emits_one_camera_facing_ring_and_a_sphere() (+28 more)

### Community 119 - "effects cloud_projectile"
Cohesion: 0.05
Nodes (45): ALATTACK1, ALATTACK2, ALATTACK3, ALATTACK4, BLUE, CloudParams, FADE_IN_PER_FRAME, FADE_OUT_PER_FRAME (+37 more)

### Community 120 - "effects healsp"
Cohesion: 0.07
Nodes (34): ctx(), cylinder_alpha(), CYLINDER_HEIGHTS, CYLINDER_MAX_ALPHAS, cylinder_max_alphas_stack_from_inside_out(), CYLINDER_RADII, CYLINDER_SIDES, CYLINDER_TEXTURE (+26 more)

### Community 121 - "effects hit"
Cohesion: 0.09
Nodes (33): ctx(), debris_particles_have_3d_velocity_and_decay(), DebrisBurst, effect_dies_after_total_duration(), FADE_IN_FRAMES, FRAMES_PER_SECOND, HIT1, hit1_emits_side_laid_ring_plus_three_segments_per_particle() (+25 more)

### Community 122 - "effects mapzone"
Cohesion: 0.08
Nodes (38): BOB_AMP, BOB_SPEED_DEG_PER_FRAME, count(), draws(), FADE_IN_FRAMES, FIELD_SPIN_DEG_PER_FRAME, FPS, GLOW4 (+30 more)

### Community 123 - "src controls"
Cohesion: 0.05
Nodes (39): Background, Black, Checkerboard, White, LEGEND_BG_COLOR, LEGEND_DESC_COLOR, LEGEND_ENTRIES, LEGEND_KEY_COLOR (+31 more)

### Community 124 - "src rendering_viewer"
Cohesion: 0.08
Nodes (20): App, dylib_mtime(), entity_screen_pos(), find_dylib(), FRAME_INTERVAL, GRID_CELL_H, GRID_CELL_W, GRID_COLS (+12 more)

### Community 125 - "effects pokjuk"
Cohesion: 0.06
Nodes (34): COLORS, count(), DRIFT_UP_PER_FRAME, FRAMES_PER_SECOND, LAUNCH_INTERVAL, NUM_ROCKETS, ORIGIN_UP, Phase (+26 more)

### Community 126 - "effects warp_zone"
Cohesion: 0.04
Nodes (44): BASE_DURATION_FRAMES, BASE_DURATION_S, BASE_FADE_IN_FRAMES, BASE_FADE_OUT_AT_FRAME, BASE_MAX_ALPHA, BASE_RADIUS, BASE_TEXTURE, CYCLE_FRAMES (+36 more)

### Community 127 - "ui-component confirm_dialog"
Cohesion: 0.07
Nodes (27): BTN_BOTTOM, BTN_FIRST_RIGHT, BTN_SPACING, build_with_no_state_returns_early(), CANCEL_BTN, CANCEL_BTN_ID, close_with_cancel_calls_cancel(), close_without_cancel_calls_ok() (+19 more)

### Community 128 - "effects wink"
Cohesion: 0.09
Nodes (33): CameraView, action_follows_camera_quadrant(), action_for_angle(), ANIM_SPEED, cam_at(), camera_longitude_deg(), FRAMES_PER_SECOND, MEf02Effect (+25 more)

### Community 129 - "effects cloud"
Cohesion: 0.10
Nodes (35): GroundSampler, altitude_gated_field_only_shows_above_the_threshold(), Cloud, CLOUD2, CLOUD3, CLOUD4, CLOUD5, CLOUD6 (+27 more)

### Community 130 - "effects bash3d"
Cohesion: 0.09
Nodes (32): APEX_Y_OFFSET, BASH3D, BASH3D2, bash3d2_starts_immediately_with_8_sub_instances_linear_growth(), BASH3D3, BASH3D4, BASH3D5, bash3d_alpha_pulses_then_fades() (+24 more)

### Community 131 - "effects bottom_magnus"
Cohesion: 0.09
Nodes (36): animated_height(), BottomMagnusEffect, BottomMagnusParams, draws(), FADE_IN_FRAMES, FADE_IN_SECS, FOGWALL, fogwall_emits_additive_dark_pillar() (+28 more)

### Community 132 - "effects potion_pillar"
Cohesion: 0.08
Nodes (32): AWAKENING, awakening_delays_pillar_until_frame_thirty_but_plays_str_from_start(), AWAKENING_DURATION_MS, CONCENTRATION, CONCENTRATION_DURATION_MS, concentration_shows_white_pillar_from_frame_zero_with_str_overlay(), ctx(), dies_after_total_duration() (+24 more)

### Community 133 - "effects sma"
Cohesion: 0.08
Nodes (28): BAND_DURATION_FRAMES, BAND_EMIT_PERIOD, BAND_TINT, collect(), ctx(), E_DIVISION, EMIT_FRAMES, FRAMES_PER_SECOND (+20 more)

### Community 134 - "effects soul_strike"
Cohesion: 0.08
Nodes (35): angle_config(), angle_spread_for_5_hits(), ANIM_SPEED, bolt_count_matches_hit_count(), BOLT_DURATION_FRAMES, bolt_reaches_target_by_end_of_duration(), bolt_spawn_frame(), bolt_spawn_timing_matches_formula() (+27 more)

### Community 135 - "effects waterfall"
Cohesion: 0.09
Nodes (38): BLUEFALL, BLUEFALL_90, bluefall_is_additive_blue_with_no_mist(), CELL, draws(), EMITTERS, FASTBLUEFALL, FASTBLUEFALL_90 (+30 more)

### Community 136 - "game path"
Cohesion: 0.10
Nodes (39): ACK_DELAY_FRAMES, approach_cell_is_within_reach_on_every_diagonal(), build_gat_bytes(), chase_plan_holds_while_current_dest_reaches_target(), chase_plan_repath_waits_for_cooldown(), chase_plan_repaths_when_target_leaves_dest_reach(), chase_plan_sends_walk_when_standing(), chase_plan_standing_waits_for_cooldown() (+31 more)

### Community 137 - "formats grf_integration"
Cohesion: 0.14
Nodes (39): a_dropped_variant_repeated_is_recorded_only_once(), add_file_overwrites_existing(), add_file_stores_only_normalized_ascii_names(), aliased_map_resolves_through_res_name_table(), CleanupDir, CleanupFile, create_and_add_files_roundtrip(), data_dir_beats_archive_across_korean_and_english_names() (+31 more)

### Community 138 - "effects enhance"
Cohesion: 0.08
Nodes (31): ALPHA_TEXTURE, ctx(), cylinder_and_streaks_emit_on_schedule(), CYLINDER_FADE_OUT_AT, cylinder_height(), CYLINDER_HEIGHT_ACCEL, cylinder_height_grows_then_caps(), CYLINDER_HEIGHT_SPEED (+23 more)

### Community 139 - "effects twilight"
Cohesion: 0.07
Nodes (38): ACID_BOTTLE, ALCOHOL, alpha_fades_in_holds_then_out(), billboards(), ctx(), DIST_MIN, DIST_RANGE, DRIFT_AMP (+30 more)

### Community 140 - "src overlay"
Cohesion: 0.08
Nodes (33): FontAtlas, colored_text_vertices(), push_outlined_text(), quad_vertices(), quad_vertices_uv(), text_vertices(), text_vertices_clipped(), text_vertices_scaled() (+25 more)

### Community 141 - "client connection"
Cohesion: 0.07
Nodes (14): App, App, SessionChange, Death, Logout, MapChange, Resurrect, preload_window() (+6 more)

### Community 142 - "ai context"
Cohesion: 0.06
Nodes (25): int_enum!, ActorView, AiParams, CompanionSkill, Motion, Attack, Cast, Dead (+17 more)

### Community 143 - "renderer water"
Cohesion: 0.08
Nodes (26): AMBIENT_TINTED_WATER_TYPE, build_water_mesh(), create_buffer(), create_pipeline(), make_gnd(), texture_frame_at(), water_animation_advances_two_ticks_per_frame(), WATER_FRAME_RATE (+18 more)

### Community 144 - "effects sonicblowhit"
Cohesion: 0.07
Nodes (26): baby_back_restores_to_one_then_dies(), baby_shrinks_from_one_to_one_half_and_instant_is_half(), BodyScaleEffect, FPS, giant_eases_from_one_to_one_and_a_half(), Kind, Baby, Giant (+18 more)

### Community 145 - "effects exit"
Cohesion: 0.07
Nodes (31): ctx(), cylinder_alpha(), cylinder_alpha_fades_in_then_holds_then_fades_out(), CYLINDER_FADE_IN_FRAMES, CYLINDER_FADE_OUT_AT, CYLINDER_HEIGHT, CYLINDER_MAX_ALPHA, CYLINDER_RADIUS (+23 more)

### Community 146 - "effects rg_coin"
Cohesion: 0.09
Nodes (36): ALPHA_FADE_START, alpha_fades_out_and_effect_terminates(), ALPHA_FALL_255_PER_FRAME, ALPHA_RISE_FRAMES, BLACK_SWORD, Coin, COIN_A, CoinGroup (+28 more)

### Community 147 - "effects teihit"
Cohesion: 0.09
Nodes (29): ALPHA_FALL, ALPHA_RISE, BACKSTAP, billboards(), CENTER_RISE, Dart, FRAMES_PER_SECOND, quads() (+21 more)

### Community 148 - "game chat_command"
Cohesion: 0.05
Nodes (42): ChatCommand, BangBang, BattleMode, BingBing, Doridori, ExitRoom, Help, LeaveParty (+34 more)

### Community 149 - "src controls"
Cohesion: 0.05
Nodes (33): UiTextureRef, FontAtlas, Inline, Named, White, Background, Black, Gray (+25 more)

### Community 150 - "client login"
Cohesion: 0.08
Nodes (25): account_flow_escape_on_login_returns_to_server_select(), account_flow_login_connects_char_server_directly(), account_flow_login_without_char_server_shows_error(), account_flow_select_server_then_login(), App, char_select_escape_returns_to_login(), char_server_refused_keeps_current_account_screen(), character() (+17 more)

### Community 151 - "effects bowling_bash"
Cohesion: 0.08
Nodes (33): alpha_at(), BowlingBashEffect, draws(), emits_ring_and_first_slash_at_spawn_then_expires(), FADE_OUT_AT_FRAME, FRAMES_PER_SECOND, INITIAL_RADIUS, make_slashes() (+25 more)

### Community 152 - "effects entry"
Cohesion: 0.08
Nodes (36): alpha_fade_out(), dies_after_duration(), draws(), DURATION_FRAMES, DURATION_S, emits_two_cylinders_with_opposing_spin_and_8strip_inner(), EntryEffect, FRAMES_PER_SECOND (+28 more)

### Community 153 - "effects frost_diver"
Cohesion: 0.10
Nodes (32): alpha_fades_in_final_window(), derive_anchors(), dies_when_all_spikes_expire(), draws(), FADE_OUT_FRAMES, fd2_emits_eight_spikes_at_frame_zero(), fd_spike_count_stays_inside_orig_range(), fd_staggers_spawn_across_burst_window() (+24 more)

### Community 154 - "effects revive"
Cohesion: 0.08
Nodes (29): ALPHA_MAX, ctx(), cylinders(), dies_after_last_ring_finishes(), FOLLOWUP_INNER, FOLLOWUP_INNER_ACCEL, FOLLOWUP_INNER_SPEED, FOLLOWUP_LONG_ACCEL_DEG (+21 more)

### Community 155 - "effects spraypond"
Cohesion: 0.07
Nodes (37): Burst, CREST_DURATION_FRAMES, CREST_HALF_TANGENT, CREST_HEIGHT_HALF, CREST_MAX_ALPHA, CREST_RADIUS, CREST_SPAWN_PERIOD_FRAMES, CREST_TEXTURE (+29 more)

### Community 156 - "game npc_shop"
Cohesion: 0.10
Nodes (14): base_price_differs_from_adjusted_when_skill_applies(), make_item(), NpcShopData, NpcShopMode, Buy, Sell, sample_buy_items(), sample_sell_items() (+6 more)

### Community 157 - "ui-core draw"
Cohesion: 0.09
Nodes (36): UiVertex, .LAYOUT, wrap_title_lines(), wrapped_title_reopens_the_colour_run_a_break_landed_in(), colored_word_wrap(), colored_word_wrap_reopens_the_active_code_on_each_line(), ColoredSpan, OUTLINE_RING_8 (+28 more)

### Community 158 - "ui-component skill_tree_window"
Cohesion: 0.05
Nodes (31): ARW_LEFT_TEX, ARW_RIGHT_TEX, ARW_SIZE, character_with_upgradable_skill(), CLOSE_BTN, CLOSE_OFF_TEX, CLOSE_ON_TEX, double_clicking_the_level_up_button_only_spends_points() (+23 more)

### Community 159 - "game movement"
Cohesion: 0.13
Nodes (19): App, correct_to_cell_blends_visual_offset_without_moving_logical(), CORRECTION_BLEND, DEFAULT_WALK_SPEED, direction_from_delta(), direction_from_positions_all_eight_directions(), direction_from_positions_same_position_returns_none(), make_path_node() (+11 more)

### Community 160 - "tests qa_grf_build_adversarial"
Cohesion: 0.11
Nodes (25): normalize(), all_skills(), collect(), has_identity_tables(), MAX_EFST_ID, MAX_HEADGEAR_VIEW_ID, MAX_JOB_ID, MAX_SKILL_ID (+17 more)

### Community 161 - "effects body_buff"
Cohesion: 0.09
Nodes (28): Afterimage, BLUR_EXPLOSION_SPIRITS, BLUR_OVERTHRUST, blur_params(), BodyBuffEffect, BUNSIN_BLUR, BUNSINJYUTSU, bunsinjyutsu_is_a_blue_tint_with_afterimage_and_no_str_or_sfx() (+20 more)

### Community 162 - "effects animated_texture_billboard"
Cohesion: 0.08
Nodes (34): AnimatedTextureBillboardEffect, ctx(), cycles_through_all_thirteen_textures_in_step_increments(), DEFAULT_DELTA_Y, DEFAULT_DISTANCE, DUST, DUST_ALPHA, DUST_TEXTURES (+26 more)

### Community 163 - "effects body_tint"
Cohesion: 0.08
Nodes (38): BLUEBODY, BLUEHIT, CHEMICALBODY, DoubleBody, DOUBLECASTBODY, FALCONASSAULT, FPS, GREENBODY (+30 more)

### Community 164 - "effects bottom_volcano"
Cohesion: 0.08
Nodes (32): ALPHA_FADE_IN_PER_FRAME, ALPHA_FADE_OUT_PER_FRAME, BASE_DISTANCE, BASE_RISE_ANGLE_DEG, BottomVolcanoEffect, BottomVolcanoParams, DISTANCE_GROWTH_PER_FRAME, DISTANCE_MAX (+24 more)

### Community 165 - "effects electric"
Cohesion: 0.11
Nodes (28): AIMED, aimed_bolts_point_at_the_target_and_peak_mid_bolt(), AlphaLaw, MidPeaked, TipBiased, Arc, bolt_grows_then_fades_and_dies(), ColorLaw (+20 more)

### Community 166 - "effects hit2"
Cohesion: 0.08
Nodes (32): ANGLE_JITTER_DEG, camera_right_up(), ctx(), DURATION_MAX_FRAMES, DURATION_MIN_FRAMES, effect_dies_after_petals_finish(), FADE_IN_FRAMES, FRAMES_PER_SECOND (+24 more)

### Community 167 - "src browser"
Cohesion: 0.07
Nodes (24): BG_COLOR, BrowserTab, Dungeons, Fields, Other, Towns, classifies_and_filters_maps(), classify() (+16 more)

### Community 168 - "ui-component hot_reload"
Cohesion: 0.05
Nodes (7): ACCOUNT_COMPONENTS, COMPANION_COMPONENTS, GAME_COMPONENTS, HotCreateFn, MAP_COMPONENTS, SHOP_COMPONENTS, SOCIAL_COMPONENTS

### Community 169 - "effects opt3"
Cohesion: 0.09
Nodes (30): ALL_BITS, body_change_buffs_do_not_stack(), BODY_CHANGE_ORDER, fury_wears_the_blur_alongside_its_spheres(), monster_opt3_reaction(), monsters_show_a_reduced_set(), OPT3_ASSUMPTIO, OPT3_AURABLADE (+22 more)

### Community 170 - "game guild"
Cohesion: 0.10
Nodes (18): GUILD_MENU_ON_MAP_ENTRY, AccessibleMap, GuildMemberAppearance, Guild, GUILD_PERM_EXPEL, GUILD_PERM_INVITE, GUILD_PERM_STORAGE, GuildBanEntry (+10 more)

### Community 171 - "effects cartrevolution"
Cohesion: 0.07
Nodes (33): BURST_FRAMES, CartRevolutionEffect, dies_after_parent_emitter_finishes(), emits_both_bursts_and_carries_str_overlay(), fade_alpha(), FRAMES_PER_SECOND, PARENT_DURATION_FRAMES, radius_at() (+25 more)

### Community 172 - "effects magic_bolt"
Cohesion: 0.05
Nodes (38): BOLT_FADE_START, BOLT_LIFE_FRAMES, BOLT_SPEED_PER_FRAME, FIRE_FRAMES, FIRE_SPRITES, FIRE_TEXTURES, FIRE_TOTAL_DURATION_MS, FRAMES_PER_SECOND (+30 more)

### Community 173 - "effects orbit_burst"
Cohesion: 0.10
Nodes (25): ANIM_FRAMES_PER_MOTION, count_particles(), ctx(), FRAMES_PER_SECOND, OrbitBurstParams, OrbitParticle, PARTICLE_SPRITE, random_longitude() (+17 more)

### Community 174 - "game item_resource_table"
Cohesion: 0.07
Nodes (12): get_resource_name_for_dispatches_by_identified(), get_resource_name_returns_identified(), IDENTIFIED_PATH, item_icon_path_builds_grf_path(), ItemResourceTable, make_table(), UNIDENTIFIED_PATH, ExampleCtx (+4 more)

### Community 175 - "network sender"
Cohesion: 0.10
Nodes (32): App, build_action_request_packet_has_correct_format(), build_chat_packet_has_correct_format(), build_emotion_packet_has_correct_id_and_type(), build_action_request_packet(), build_alchemist_rank_packet(), build_blacksmith_rank_packet(), build_change_direction_packet() (+24 more)

### Community 176 - "effects effect_queue"
Cohesion: 0.17
Nodes (11): body_attached(), cancel_pending_on_drops_only_that_effect_on_that_entity(), clear_drops_pending_spawns_and_despawns(), despawn_cancels_a_same_frame_pending_spawn_of_that_key(), disabling_effects_drops_one_shots_but_keeps_keyed_spawns(), EffectQueue, is_caster_link_effect(), keyed_spawn_and_despawn_channel_round_trip() (+3 more)

### Community 177 - "effects grandcross"
Cohesion: 0.09
Nodes (32): BEAM_BASE_Y, BEAM_HALF_X, BEAM_HALF_Z, BEAM_MAX_HEIGHT, BEAM_RAMP_PER_FRAME, black_variant_uses_black_textures(), CORNER, DRAIN_PER_FRAME (+24 more)

### Community 178 - "effects hitdark"
Cohesion: 0.08
Nodes (28): ANIM_FRAMES_PER_MOTION, ctx(), DARK_RGB, DarkParticle, dies_after_debris_expires(), emits_ring_plus_four_dark_particles_at_spawn(), FRAMES_PER_SECOND, HEADING_RAD (+20 more)

### Community 179 - "effects napalmbeat"
Cohesion: 0.10
Nodes (34): advance(), alpha_fades_in_and_out(), ANIM_SPEED, ctx(), deterministic_offsets_from_same_position(), dies_after_total_duration(), draw_count(), earlier_particles_expire_while_later_ones_live() (+26 more)

### Community 180 - "effects volcano"
Cohesion: 0.11
Nodes (28): alpha_ramps_up_then_down(), DELUGE, DISTANCE_GROWTH_PER_FRAME, draws(), each_variant_emits_four_emitters_with_its_texture(), effect_dies_after_visible_burst(), FRAMES_PER_SECOND, frustum_fields() (+20 more)

### Community 181 - "effects status_buff"
Cohesion: 0.12
Nodes (24): devil_blind_effect(), devil_blind_effect_covers_every_level(), DEVIL_BLIND_MAX_LEVEL, EFST_DEVIL1, EFST_MOON, EFST_SG_MOON_WARM, EFST_SG_STAR_WARM, marionette_wears_the_same_body_on_both_channels() (+16 more)

### Community 182 - "formats flat_map"
Cohesion: 0.12
Nodes (37): build_flat_map(), build_gat(), build_gnd(), build_rsw(), expected_walkable(), FlatMapFiles, FlatMapSpec, GAT_BLOCKED (+29 more)

### Community 183 - "effects cone"
Cohesion: 0.08
Nodes (28): ConeEffect, ctx(), FADEOUT_AT, FRAMES_PER_SECOND, GRAV_ACCEL, GRAV_SPEED_INIT, GRAV_Y_INIT, LONG_ACCEL_DEG (+20 more)

### Community 184 - "effects fireball"
Cohesion: 0.10
Nodes (28): draws(), FIREBALL_SPRITE, FireballEffect, FireballParticle, FRAMES_PER_SECOND, LAST_SPAWN_FRAME, lead_white_trail_golden_decreasing_alpha(), PARTICLE_ANIM_TICKS (+20 more)

### Community 185 - "effects sparkle_column"
Cohesion: 0.11
Nodes (31): alpha_255(), ALPHA_FULL, ANGLE_MAX, draws(), DRIFT_PER_FRAME, DRIFT_SIGNS, FADE_SLOPE, FRAMES_PER_SECOND (+23 more)

### Community 186 - "effects stin"
Cohesion: 0.11
Nodes (24): BLUE, CARD_UV, ctx(), FRAMES_PER_SECOND, GREEN, HOMING_TURN, motion_trail_grows_to_cap_then_fades(), quads() (+16 more)

### Community 187 - "game ailment"
Cohesion: 0.07
Nodes (36): ailment_overlays(), ailment_tint(), ailment_visual(), ailment_visual_tint_precedence_and_motion_lock(), AilmentVisual, BURNING, burning_tint_below_poison(), EFST_BURNING (+28 more)

### Community 188 - "resources src"
Cohesion: 0.06
Nodes (9): paths!, all_static_paths_are_normalized(), dump(), keys(), NAMES, normalized_keys_match_the_snapshot(), SEXES, SNAPSHOT (+1 more)

### Community 189 - "ui-component login_server_list_window"
Cohesion: 0.07
Nodes (27): arrow_keys_navigate_and_enter_selects(), BTN_BOTTOM, CANCEL_BTN, CANCEL_BTN_RIGHT, CANCEL_ID, escape_exits(), FALLBACK_BTN_H, FALLBACK_BTN_W (+19 more)

### Community 190 - "ui-component server_list_window"
Cohesion: 0.07
Nodes (27): arrow_keys_navigate_selection(), BTN_BOTTOM, CANCEL_BTN, CANCEL_BTN_RIGHT, CANCEL_ID, enter_with_selection_emits_request_select_server(), escape_emits_back_to_login(), FALLBACK_BTN_H (+19 more)

### Community 192 - "client inventory"
Cohesion: 0.06
Nodes (11): App, BIND_ON_EQUIP_COLOR, MSI_CANT_GET_ITEM, MSI_CANT_GET_ITEM_BECAUSE_COUNT, MSI_CANT_GET_ITEM_BECAUSE_WEIGHT, MSI_CANT_GET_ITEM_OVERCOUNT_ONEITEM, MSI_ITEM_COMPOUNDING_FAIL, MSI_ITEM_COMPOUNDING_SUCCEESS (+3 more)

### Community 193 - ".github ci"
Cohesion: 0.06
Nodes (35): defaults, runs-on, steps, concurrency, cancel-in-progress, group, run, env (+27 more)

### Community 194 - "effects body_tint"
Cohesion: 0.11
Nodes (19): bluebody_is_slower_than_bluehit(), BodyTintEffect, chemicalbody_flashes_white_then_fades_a_blue_multiply_tint(), falconassault_spins_the_facing_without_tinting(), flicker_glows_during_window_with_one_shot_quake_and_sfx(), flicker_rgb(), hit_alpha(), hit_flash_alpha() (+11 more)

### Community 195 - "effects bottom_vertical"
Cohesion: 0.12
Nodes (31): ASSASSINCROSS, BottomVerticalEffect, BottomVerticalParams, build_strips(), crossed_quartet_strips_have_distinct_random_endpoints(), DISSONANCE, dissonance_emits_four_additive_strips_converging_on_master(), DONTFORGETME (+23 more)

### Community 196 - "effects spherewind"
Cohesion: 0.10
Nodes (27): spread(), BABY, baby_fades_in_expands_then_self_terminates(), BABY_TOTAL_DURATION_MS, bands_span_a_sphere_not_a_plane(), BLUE_TINT, ctx(), EMITTERS_PER_LAUNCH (+19 more)

### Community 197 - "effects defender"
Cohesion: 0.10
Nodes (30): ALPHA_PEAK, alpha_ramps_in_then_fades_out(), DEFENDER, DefenderEffect, DefenderParams, dies_after_total_frames(), draws(), emits_four_layered_rings_with_distinct_radii_and_spin() (+22 more)

### Community 198 - "effects peong"
Cohesion: 0.10
Nodes (26): blooms_in_promptly_after_spawn(), BURST_PER_SECTOR, BURST_SECTORS, draws(), effect_dies_after_the_bloom(), FRAMES_PER_SECOND, Kind, Burst (+18 more)

### Community 199 - "effects tripleattack"
Cohesion: 0.10
Nodes (26): alpha_fades_in_then_out_and_self_terminates(), arrow_vulcan_emits_far_more_streaks_than_melee(), ctx(), FRAMES_PER_SECOND, heading_of(), MAGENTA, PALE_YELLOW, PROJECTILE_FLIGHT (+18 more)

### Community 200 - "effects yufitel_hit"
Cohesion: 0.10
Nodes (26): BALL_ALPHA, BALL_FRAMES_PER_STEP, BALL_SIZE, BALL_START_FRAME, billboards(), both_quads_track_the_entity(), both_variants_cycle_their_own_textures(), BURST_FADE_START_FRAME (+18 more)

### Community 201 - "renderer src"
Cohesion: 0.07
Nodes (7): background_mode_cycle_round_trip(), BackgroundMode, Clear, GroundProxy, RswMap, Renderer, StatusLine

### Community 202 - "ui-component item_info_window"
Cohesion: 0.12
Nodes (18): card_item_sets_is_card_flag(), CardIllustration, close_item_does_not_close_card(), collection_path_built_from_resource_name(), damaged_item_sets_flag(), equipment_always_shows_card_section(), ItemInfoWindow, make_data_table() (+10 more)

### Community 203 - "effects multibody"
Cohesion: 0.11
Nodes (23): WeaponLight, Glow, None, Spark, ASSUMPTIO, assumptio_glow_pulses_faster_the_more_body_layers_are_drawn(), dies_after_window(), DoublePulse (+15 more)

### Community 204 - "effects chookgi"
Cohesion: 0.12
Nodes (28): ALPHA_PEAK, ALPHA_RAMP_PER_FRAME, alpha_ramps_in(), billboard_alpha(), billboards(), CHOOKGI, CHOOKGI2, CHOOKGI3 (+20 more)

### Community 205 - "effects ghost"
Cohesion: 0.10
Nodes (29): ANIM_SPEED, BAT, BAT2, bat2_orbit_is_a_figure_eight_and_effect_self_terminates(), BAT_SPRITE, BOB_AMP, camera_longitude_deg(), ctx_cam() (+21 more)

### Community 206 - "effects gravitation"
Cohesion: 0.09
Nodes (26): ACCEL_INIT, ALPHA, BURY_DEPTH, EXTEND_ACCEL, EXTEND_SPEED, fires_one_short_camera_shake(), four_faint_shards_buried_at_the_cell_centre(), FRAME_DT (+18 more)

### Community 207 - "effects light_sphere"
Cohesion: 0.08
Nodes (27): behind_draws(), Blade, BLADE_ALPHA, BLADE_COLOR_A, BLADE_COLOR_B, BLADE_COUNT, BLADE_FADE_IN_FRAMES, BLADE_FADE_OUT_FRAMES (+19 more)

### Community 208 - "effects super_angel"
Cohesion: 0.11
Nodes (30): ANGEL2, angel2_layers_present_with_wing_echo_fan(), ANGEL3, angel3_uses_hanbok_layers_at_lower_offset(), AngelLayer, ctx(), effect_self_terminates(), FRAMES_PER_SECOND (+22 more)

### Community 209 - "effects warp"
Cohesion: 0.10
Nodes (27): draws(), early_ring_is_filled_disc_late_ring_is_band(), FADE_START_FRAMES, first_ring_spawns_immediately(), FRAMES_PER_SECOND, INITIAL_RADIUS, PARENT_DURATION_FRAMES, PARENT_DURATION_S (+19 more)

### Community 210 - "ui-component chat_room_member_window"
Cohesion: 0.09
Nodes (10): ChatRoomMember, ChatRoomMemberWindow, created_room_makes_local_player_owner(), enter_in_input_sends_room_message(), frame(), Input, member(), message_buffer_is_capped_and_cleared_on_open() (+2 more)

### Community 211 - "formats grf"
Cohesion: 0.10
Nodes (15): encryption_flags_for_extension(), FILE_OFFSET, GrfEntry, HEADER_SIZE, index_entry(), NameCollision, parse_grf(), parse_v1_entries() (+7 more)

### Community 212 - "effects flowercast"
Cohesion: 0.09
Nodes (28): Arc, CONE_SIDES, dies_after_total_duration(), draws(), emits_eight_blue_frustum_cones(), FADE_IN_FRAMES, FADE_OUT_FRAMES, FADE_OUT_START_FRAME (+20 more)

### Community 213 - "effects soul_breaker"
Cohesion: 0.11
Nodes (24): alpha_fades_in_then_out_and_self_terminates(), BASE_DISTANCE, BASE_STEP, billboards(), CARD_UV, caster_flashes_magenta_for_the_first_frames(), ctx(), directed_slashes_fly_toward_the_target() (+16 more)

### Community 214 - "src sprite_viewer"
Cohesion: 0.12
Nodes (6): App, Args, FRAME_INTERVAL, main(), parse_args(), scan_grf_files()

### Community 215 - "effects bubble_drop"
Cohesion: 0.09
Nodes (28): ALPHA_FALL_PER_FRAME, ALPHA_MAX_255, alpha_ramps_then_fades_and_terminates(), ALPHA_RISE_PER_FRAME, BUBBLE_COLOR, bubble_falls_over_frames(), BUBBLE_SIZE, BUBBLE_TEXTURE (+20 more)

### Community 216 - "effects casting_ring"
Cohesion: 0.12
Nodes (26): alpha_starts_seeded_then_climbs_to_the_cap_and_holds(), ALPHA_STEP_PER_FRAME, BEGINSPELL8, CastingRingEffect, CastingRingParams, emits_three_flared_rings_centered_on_caster(), FADE_IN_FRAMES, FRAMES_PER_SECOND (+18 more)

### Community 217 - "effects gumgang2"
Cohesion: 0.09
Nodes (29): alpha_at(), ALPHA_B_FALL_PER_FRAME, ALPHA_B_PEAK, ALPHA_B_RISE_PER_FRAME, ALPHA_DIVISOR, ALPHA_RISE_FRAMES, cone(), dies_after_total_frames() (+21 more)

### Community 218 - "effects sightrasher"
Cohesion: 0.10
Nodes (26): BASE_PARTICLE_LIFE, dies_after_all_particles_gone(), draws(), first_wave_emits_eight_rays_per_layer(), FRAMES_PER_SECOND, NUM_DIRS, OUTWARD_SPEED, render_ctx() (+18 more)

### Community 219 - "game trade"
Cohesion: 0.09
Nodes (8): cancel_mid_trade_clears_state(), CONCLUDE_ME, CONCLUDE_OTHER, full_round_trip_completes_and_resets(), item(), TRADE_MAX_SLOTS, TRADE_ZENY_INDEX, TradeData

### Community 220 - "ui-component hotkey_config_window"
Cohesion: 0.11
Nodes (10): CaptureTarget, Emotion, Interface, HotkeyConfigWindow, Row, staged_capture_flow_across_tabs_produces_dirty_bindings_once(), Tab, .ALL (+2 more)

### Community 221 - "ui-component quest_tracker"
Cohesion: 0.09
Nodes (26): a_window_covering_the_header_takes_the_click(), baseline(), BELOW_PANEL, BOTTOM_PAD, Built, clipped_text(), frame(), full_log() (+18 more)

### Community 222 - "src tables"
Cohesion: 0.13
Nodes (30): merge_tables(), write_merged(), chunk_records(), content(), description_bodies_may_contain_a_separator(), fixed_arity_records_span_lines(), is_blank_or_comment(), is_key_token() (+22 more)

### Community 223 - "effects begin_asura"
Cohesion: 0.06
Nodes (31): CHAMPION_DISTANCE, CHAMPION_X, CORE_HOLD_FRAMES, ELEMENTAL_DISTANCE, FADE_PER_FRAME, FRAMES_PER_SECOND, GLYPH_LIFE_FRAMES, GROUP2_DELAY (+23 more)

### Community 224 - "effects earthspike"
Cohesion: 0.10
Nodes (27): CENTER_HEIGHT, CENTER_SIZE, CENTER_TILT_DEG, central_blade_erupts_overshoots_then_settles(), draws(), DURATION_FRAMES, EARTHSPIKE, EarthSpikeEffect (+19 more)

### Community 225 - "effects grimtooth"
Cohesion: 0.11
Nodes (23): ALPHA, caster_on_target_lays_a_single_spike(), DURATION_FRAMES, FADE_OUT_FRAMES, GrimToothEffect, HEIGHT, lcg_next(), render_ctx() (+15 more)

### Community 226 - "effects mappillar"
Cohesion: 0.12
Nodes (24): advance(), ctx(), FRAMES_PER_SECOND, full_height_held_after_grow_window(), HEIGHT_SCALE, MAPPILLAR, MAPPILLAR2, mappillar2_uses_distant_base_radius() (+16 more)

### Community 227 - "effects sakura"
Cohesion: 0.12
Nodes (24): action_index_varies_across_petals(), ALPHA, ANIM_SPEED_TICKS, FRAMES_PER_SECOND, MAPLE, MAPLE_SPRITE, maple_uses_its_sprite_and_action_zero(), Petal (+16 more)

### Community 228 - "effects sight"
Cohesion: 0.13
Nodes (22): ctx(), FRAMES_PER_SECOND, ORBIT_RADIUS, OrbitEffect, Params, Particle, PARTICLE2_SPRITE, ParticleParams (+14 more)

### Community 229 - "effects yupitel"
Cohesion: 0.11
Nodes (26): BALL_FRAME_S, BALL_SIZE, BALL_TEXTURES, both_use_additive_blend(), CENTER_ALPHA, center_has_reduced_alpha_ball_has_full(), CENTER_SIZE, CENTER_TEXTURE (+18 more)

### Community 230 - "renderer global_uniforms"
Cohesion: 0.13
Nodes (8): CameraUniform, build_bind_group(), CellLightUniform, create_cell_light_texture(), FogUniform, GlobalUniforms, LightUniform, PointLightGpu

### Community 231 - "ui-component dialog_container"
Cohesion: 0.11
Nodes (25): container_uses_fallback_when_no_grf(), container_uses_nine_slice_when_grf(), draw_fallback(), draw_nine_slice(), fallback_draws_background_and_border(), from_texture_sizes_extracts_dimensions(), from_texture_sizes_returns_none_on_missing(), nine_slice_center_geometry() (+17 more)

### Community 232 - "ui-core windows"
Cohesion: 0.10
Nodes (14): resolve_from_os(), DEAD_KEY_FLAG, GetKeyboardLayout(), Hkl, labels(), MapVirtualKeyExW(), MAPVK_VK_TO_CHAR, MAPVK_VSC_TO_VK_EX (+6 more)

### Community 233 - "game quest"
Cohesion: 0.12
Nodes (10): App, QUEST_MARKER_NONE, add_dedups_and_remove_drops(), login_burst_builds_quests_with_totals(), MARKER_ACTION_BASE, Quest, QuestHuntEntry, QuestListEntry (+2 more)

### Community 234 - "client party"
Cohesion: 0.06
Nodes (3): App, PartyMemberData, req_wear_equip_ack_parses_pre_20101123_layout()

### Community 235 - "effects cartter"
Cohesion: 0.11
Nodes (24): alpha_decays_to_zero_and_terminates(), ALPHA_FALL_PER_FRAME, ALPHA_INIT_255, CartterEffect, DECAY_START_FRAME, dormant_until_frame_30_then_48_sparkles(), FRAMES_PER_SECOND, LIFE_FRAMES (+16 more)

### Community 236 - "effects colorpaper"
Cohesion: 0.11
Nodes (23): ALPHA_CAP, ALPHA_FADE_IN, ALPHA_FADE_OUT, Chip, CHIP_COUNT, CHIP_SCALE, chips_fall_and_tumble(), ColorpaperEffect (+15 more)

### Community 237 - "effects grimtooth_atk"
Cohesion: 0.10
Nodes (23): STONE_TEXTURE, ALPHA, alpha_fades_in_final_window(), BASE_OFFSETS, draws(), DURATION_FRAMES, emits_three_splayed_blades_then_dies(), FADE_OUT_FRAMES (+15 more)

### Community 238 - "effects guard"
Cohesion: 0.11
Nodes (23): alpha_rises_holds_then_dies_and_tint_per_variant(), COLUMNS, DEATH_PROCESS, draws_after(), FADE_OUT_START, FRAMES_PER_SECOND, GOLD, GOLD_LAYERS (+15 more)

### Community 239 - "effects kouenka"
Cohesion: 0.11
Nodes (22): draws(), FADE_OUT_FRAMES, FRAMES_PER_SECOND, KouenkaEffect, PEAK_ALPHA, Petal, render_ctx(), RING_RADIUS (+14 more)

### Community 240 - "effects sandwind"
Cohesion: 0.09
Nodes (24): ctx(), dies_after_full_lifetime(), drift(), FRAMES_PER_SECOND, PARENT_DURATION_FRAMES, Particle, PARTICLE_ALPHA, PARTICLE_DURATION_MAX_FRAMES (+16 more)

### Community 241 - "effects storm_kick"
Cohesion: 0.11
Nodes (29): alpha_ramps_then_fades(), body_yaw_only_during_spin_window(), ctx(), draws(), emits_ten_plates_plus_two_gust_rings(), FRAMES_PER_SECOND, funnel_is_inverted_and_spins(), HEIGHT_STEP (+21 more)

### Community 242 - "effects turnundead"
Cohesion: 0.09
Nodes (27): ctx(), dies_after_phase2(), draw_at(), FRAMES_PER_SECOND, HALO_FADE_IN_FRAMES, HALO_FADE_OUT_AT, HALO_HEIGHT_OFFSET, HALO_INITIAL_RADIUS (+19 more)

### Community 243 - "effects sfx"
Cohesion: 0.13
Nodes (28): cue_positions_and_repeat_schedule_reach_the_emission(), effect_sound(), effect_sound_lookup(), emit(), emit_cue(), at!, at_depth!, fixed_at0! (+20 more)

### Community 244 - "ui-component context_menu"
Cohesion: 0.07
Nodes (26): a_press_the_world_consumed_still_closes_the_menu(), ContextMenu, ContextMenuAction, AccountName, AdoptBaby, ChangeChatOwner, ChangeGuildPosition, CompanionAiConfig (+18 more)

### Community 245 - "ui-component hud_menu"
Cohesion: 0.10
Nodes (24): a_click_beside_the_column_is_left_to_the_world(), a_click_in_a_gap_emits_nothing_and_does_not_reach_the_world(), build_at(), Built, BUTTON_BASE_ID, BUTTON_COUNT, BUTTON_GAP, button_rect() (+16 more)

### Community 246 - "src gif_export"
Cohesion: 0.09
Nodes (13): BUFFER_SIZE, BYTES_PER_PIXEL, CaptureTarget, DEFAULT_DURATION_MS, GIF_DELAY_HUNDREDTHS, GIF_FPS, GIF_H, GIF_W (+5 more)

### Community 247 - "src grf_build"
Cohesion: 0.13
Nodes (25): main(), mb(), parse_args(), Parsed, Help, Run, USAGE, build() (+17 more)

### Community 248 - "client companion"
Cohesion: 0.09
Nodes (10): App, HOM_STATE_ACK, HOM_STATE_HUNGRY, HOM_STATE_INTIMACY, MSI_NOT_EXIST_PET_FOOD, SWEAT, update_skill(), HomunculusProperty (+2 more)

### Community 249 - "game pk_rank"
Cohesion: 0.09
Nodes (15): ClipData, App, locked_sprite_tint(), App, COMPANION_TARGET_RAISE, target_cursor_clips(), DIGIT_STEP, digits() (+7 more)

### Community 250 - "effects heal"
Cohesion: 0.09
Nodes (29): ABSORBSPIRITS_SLOTS, ALPHA_MAX, BIGPORTAL2_SLOTS, BIGPORTAL_SLOTS, BIGPORTAL_VIOLET, BLUE, DIVISION, ENTRY2_PULSE_FRAMES (+21 more)

### Community 251 - "effects heavensdrive"
Cohesion: 0.10
Nodes (24): ACCEL_INIT, blade_rises_then_sinks_back_down(), BURY_DEPTH, CHANGE_ACCEL, CHANGE_POINT_FRAME, CHANGE_SPEED, draws(), DURATION_FRAMES (+16 more)

### Community 252 - "effects providence"
Cohesion: 0.09
Nodes (23): alpha_fades_in_then_out_over_lifetime(), dies_after_parent_duration(), emits_four_flared_rings_and_carries_providence_str(), FADE_IN_FRAMES, FADE_OUT_FRAMES, FRAMES_PER_SECOND, FULL_ARC_RAD, HEIGHT_SCALE (+15 more)

### Community 253 - "effects soullink"
Cohesion: 0.12
Nodes (22): ALPHA_DRAIN_PER_FRAME, ALPHA_DRAIN_START, ALPHA_PEAK, ALPHA_RAMP_PER_FRAME, draws(), FRAMES_PER_SECOND, glyph_cascade_and_soul_light_both_present(), light() (+14 more)

### Community 254 - "effects waterball2"
Cohesion: 0.12
Nodes (23): ANIM_SPEED, ctx(), dies_after_strand_drains(), DURATION_FRAMES, FRAMES_PER_SECOND, GRAV_ACCEL, GRAV_SPEED_INIT, head_rises_then_sinks() (+15 more)

### Community 255 - "ui-component status_icon_bar"
Cohesion: 0.10
Nodes (22): ActiveStatus, BASIC_INFO_FRAME_BOTTOM, a_status_without_an_icon_leaves_no_gap_in_the_row(), category_color(), FINAL_WINDOW_MS, GAP, hovers_an_icon(), ICON (+14 more)

### Community 256 - "rendering-viewer-hot src"
Cohesion: 0.08
Nodes (15): flat_screen_offset(), pixels_per_world_unit(), entity_screen_pos(), GLOBAL, GRID_CELL_H, GRID_CELL_W, GRID_COLS, GRID_OFFSET_X (+7 more)

### Community 257 - "client chat"
Cohesion: 0.07
Nodes (22): ARROWFAIL_SUCCESS, bgr(), bgr_reads_blue_from_the_high_byte(), JOB_ASSASSIN, JOB_ASSASSIN_CROSS, JOB_BABY_ASSASSIN, JOB_GUNSLINGER, JOB_NINJA (+14 more)

### Community 258 - "effects linelink"
Cohesion: 0.11
Nodes (21): FRAMES_PER_SECOND, LINELINK, LINELINK2, LINELINK2_DURATION_MS, LINELINK3, LINELINK3_DURATION_MS, LINELINK_DURATION_MS, linelink_tracks_live_endpoints_and_renders_two_cylinders() (+13 more)

### Community 259 - "effects hit5_6"
Cohesion: 0.13
Nodes (22): ctx(), effect_dies_after_duration(), FRAMES_PER_SECOND, HIT5, hit5_petals_larger_than_hit6_petals(), HIT5_TOTAL_DURATION_MS, HIT6, HIT6_TOTAL_DURATION_MS (+14 more)

### Community 260 - "effects wind"
Cohesion: 0.11
Nodes (24): ALPHA_CAP, ALPHA_RAMP_FRAMES, ALPHA_RAMP_STEP, arc_expands_and_rotation_spins(), ARC_GROWTH_PER_FRAME_DEG, ARC_MAX_DEG, dies_after_total_frames(), draws() (+16 more)

### Community 261 - "formats lub"
Cohesion: 0.09
Nodes (22): Function, is_compiled_chunk(), LUA50, LUA51, LuaState, OP_GETGLOBAL, OP_GETTABLE, OP_LOADK (+14 more)

### Community 262 - "game hotkey"
Cohesion: 0.11
Nodes (12): cycle_visibility(), HOTKEY_COLS, HOTKEY_ROWS, HOTKEY_TOTAL, HotkeyBar, HotkeySlotContent, Empty, Item (+4 more)

### Community 263 - "game server_time"
Cohesion: 0.17
Nodes (16): clamped_conversion_never_returns_future(), ema_converges_toward_recent_values(), estimated_server_tick_extrapolates(), initial_state_not_synced(), LATE_PACKETS_BEFORE_STEP, LATE_STEP_MS, latency_coupled_clock_reads_behind_snaps_forward_and_steps_back_after_four_late_packets(), observe_forward_snaps_estimate_never_trails() (+8 more)

### Community 264 - "renderer grid_selector"
Cohesion: 0.10
Nodes (11): create_pipeline(), generate_grid_border_texture(), GRID_WALKABLE_COLOR, GRID_WATER_COLOR, GRID_Y_OFFSET, GridSelectorRenderer, GridSelectorVertex, .LAYOUT (+3 more)

### Community 265 - "ui-core theme"
Cohesion: 0.07
Nodes (29): FallbackPalette, .BTN_BORDER, .BTN_BORDER_ACTIVE, .BTN_FACE_BOT, .BTN_FACE_MID, .BTN_FACE_TOP, .BTN_HOVER_BOT, .BTN_HOVER_MID (+21 more)

### Community 266 - "src controls"
Cohesion: 0.08
Nodes (26): map_key(), ViewerAction, ClearTarget, CycleBackground, NextAction, NextDirection, NextEffect, NextHead (+18 more)

### Community 267 - "client marriage"
Cohesion: 0.08
Nodes (11): App, cutin_texture_path(), App, BLADE_STOP_GRIP_FRAME, char_create_error_message(), char_delete_confirm_error(), char_delete_refuse_error(), char_delete_reserve_error() (+3 more)

### Community 268 - "ui-component graphic_options"
Cohesion: 0.13
Nodes (15): monster_snap_has_a_separate_toggle_per_skill_state(), MouseSnapPrefs, SnapTarget, Companion, FloorItem, Monster, DisplayOptions, bold_name_plate_checkbox_rides_the_snapshot() (+7 more)

### Community 269 - "client animation"
Cohesion: 0.10
Nodes (9): act_event_audible(), act_with_events(), App, CROSSINGS, emit_act_events(), play_rate(), wav_named_frame_events_honour_the_throttle_and_non_wav_are_ignored(), next_rand() (+1 more)

### Community 270 - "client window_events"
Cohesion: 0.11
Nodes (14): a_saved_toggle_status_binding_still_opens_character_info(), a_window_left_closed_for_a_whole_session_still_reopens_where_it_was(), fit_keeps_exact_monitor_size(), fit_keeps_size_that_fits(), fit_portrait_monitor_limits_width(), fit_shrinks_for_os_scale(), fit_shrinks_to_small_monitor_keeping_aspect(), fit_window_to_monitor() (+6 more)

### Community 271 - "audio manager"
Cohesion: 0.13
Nodes (9): active_voices(), CACHE_EXPIRE, cache_sweep_expires_stale_entries_but_arc_stays_alive(), disabled_manager_is_noop(), init_stream(), sfx_requested_while_paused_is_discarded_not_deferred(), silent(), SoundManager (+1 more)

### Community 272 - "asset-names src"
Cohesion: 0.13
Nodes (17): BUILTIN_DICTIONARY, Dictionary, normalize(), parse_entry(), rename_with(), validate_key(), validate_value(), backslashes_become_slashes_and_ascii_is_lowercased() (+9 more)

### Community 273 - "effects agiup"
Cohesion: 0.12
Nodes (21): AC_CENTER2_TEXTURE, AgiUpEffect, dies_after_total_frames(), draws(), emits_paired_perpendicular_vertical_streaks(), FADE_IN_FRAC, FPS, hash01() (+13 more)

### Community 274 - "effects bottom_hermode"
Cohesion: 0.12
Nodes (24): ALPHA_MAX, ALPHA_RAMP_PER_FRAME, BottomHermodeEffect, BottomHermodeParams, CUBE_DISTANCE, CUBE_HEIGHT_OFFSET, draws(), FACE_B_BOTTOM (+16 more)

### Community 275 - "effects forest_light"
Cohesion: 0.13
Nodes (23): ALPHA_FADE_START, ALPHA_RAMP_FRAMES, Column, column_radius(), COLUMNS, draws_after(), FADE_DURATION_FRAMES, FOREST_RGB (+15 more)

### Community 276 - "effects teleportation"
Cohesion: 0.12
Nodes (21): BOTTOM_RADIUS, ctx(), DURATION_FRAMES, effect_dies_after_sixty_frames(), emits_a_blue_ring_frustum_starting_as_a_cylinder(), FRAMES_PER_SECOND, frustum_of(), HEIGHT_ACCEL_PER_FRAME2 (+13 more)

### Community 277 - "formats lua_table"
Cohesion: 0.13
Nodes (25): build_accessory_table(), build_accessory_table_from_lub(), decode_euc_kr(), parse_accessory_id_and_name(), parse_assignments(), parse_id_set_table(), parse_id_set_table_extracts_ids(), parse_item_description_table() (+17 more)

### Community 278 - "ui-component storage_password_window"
Cohesion: 0.12
Nodes (8): enter_mode_submits_typed_password(), frame(), set_new_mode_rejects_mismatch_then_submits_match(), short_password_is_rejected(), StoragePasswordMode, Enter, SetNew, StoragePasswordWindow

### Community 279 - "game mail"
Cohesion: 0.11
Nodes (17): ComposeItem, ComposeState, format_mail_date(), MAIL_BODY_MAX, mail_date_formats_known_timestamp(), MAIL_INBOX_CAP, MAIL_ROWS_PER_PAGE, MAIL_TITLE_MAX (+9 more)

### Community 281 - "effects firesplashhit"
Cohesion: 0.12
Nodes (20): alpha_holds_then_fades(), BODY_LIFT, dies_after_duration(), DURATION_FRAMES, FADE_IN_FRAMES, FADE_OUT_START, FIRE_RING_TEXTURE, FireSplashHitEffect (+12 more)

### Community 282 - "effects black_devil"
Cohesion: 0.13
Nodes (20): FrustumWaveMode, ArcTaper, SaintBell, Sine, a_ring_ripples_outward_then_resets(), ALPHA_PEAK, BlackDevilEffect, cones() (+12 more)

### Community 283 - "effects damage_number_effect"
Cohesion: 0.13
Nodes (20): NumberRequest, BLACK_NUMBER, BLUE_NUMBER, DAMAGE1, DAMAGE1_3, DamageNumberEffect, dies_after_duration(), DURATION_FRAMES (+12 more)

### Community 284 - "effects bottom_box"
Cohesion: 0.13
Nodes (20): BOTTOM, BOTTOM2, bottom2_shrinks_while_bottom_grows(), bottom_emits_four_walls_and_grows_then_waveringly_reverses(), BottomBoxEffect, DURATION_FRAMES, FADE_IN_FRAMES, FADE_OUT_BEFORE_END (+12 more)

### Community 285 - "effects glasswall2"
Cohesion: 0.11
Nodes (21): column_rises_and_ramps_in_then_persists(), emits_three_concentric_rising_rings_with_str_overlay(), FRAMES_PER_SECOND, FULL_ARC_RAD, Glasswall2Effect, HEIGHT_SCALE, PEAK_ALPHA, persists_past_the_normal_effect_lifetime() (+13 more)

### Community 286 - "effects lockon"
Cohesion: 0.11
Nodes (19): advance(), CHANGE_POINT_FRAMES, DEG_PER_FRAME, FRAMES_PER_SECOND, GROUND_LIFT, LOCKON_TEXTURE, LockonEffect, QUAD_OFFSET (+11 more)

### Community 287 - "effects thunderstorm2"
Cohesion: 0.13
Nodes (20): BOLT_SIZE, BRIGHT_FRAMES, dies_after_parent_duration(), draws(), DURATION_FRAMES, FADE_OUT_FRAMES, FRAMES_PER_SECOND, goes_dark_between_strikes() (+12 more)

### Community 288 - "effects factory"
Cohesion: 0.19
Nodes (24): batch_fh_dispatches_to_real_impls(), bottom_hermode_dispatches_to_world_quad_cube(), bottom_landprotector_variants_dispatch_to_world_quad_square(), bottom_light_variants_dispatch_to_world_quad_curtain(), bottom_magnus_variants_dispatch_to_frustum_pillar(), bottom_rokisweil_dispatches_to_billboard_pulse(), bottom_songs_dispatch_to_real_impl(), bottom_vertical_variants_dispatch_to_world_quad_strips() (+16 more)

### Community 289 - "game npc_dialog"
Cohesion: 0.14
Nodes (12): background_close_keeps_next_button_and_npc_id(), dialog_lifecycle(), menu_keeps_the_say_dialog_and_its_text(), NpcDialogData, NpcDialogState, DisplayingText, Idle, WaitingForDealType (+4 more)

### Community 290 - "renderer str_pipeline"
Cohesion: 0.16
Nodes (17): alpha_weighted_layers_keep_their_vertex_alpha(), build_str_effect_batches(), calculate_layer_anim(), layer_blend(), layer_quad_color(), LayerAnim, LayerBlend, load_str_texture() (+9 more)

### Community 291 - "ui-core text_input"
Cohesion: 0.21
Nodes (14): DeleteDialog, backspace_deletes_whole_selection(), backspace_removes_before_cursor(), cursor_movement_clamps(), delete_removes_after_cursor(), left_arrow_collapses_selection_without_deleting(), make_ctx(), max_length_enforced() (+6 more)

### Community 292 - "effects barrier"
Cohesion: 0.12
Nodes (20): BarrierEffect, ctx(), dies_after_duration(), draw_at(), DURATION_FRAMES, emits_single_sphere_centred_on_caster(), FADE_IN_FRAMES, FADE_OUT_START_FRAME (+12 more)

### Community 293 - "effects coldhit"
Cohesion: 0.08
Nodes (25): BODY_LIFT, FRAMES_PER_SECOND, ICE_TINT, NEEDLE_TEXTURE, NUM_SHARDS, render_ctx(), SHARD_EXTEND_FRAMES, SHARD_FADE_IN (+17 more)

### Community 294 - "effects firstaid"
Cohesion: 0.13
Nodes (22): ALPHA_DRAIN_PER_FRAME, ALPHA_PEAK, ALPHA_RAMP_PER_FRAME, alpha_ramps_in_then_fades_out(), COLOR, FADE_START_FRAME, FirstaidEffect, FRAMES_PER_SECOND (+14 more)

### Community 295 - "effects floor_aura"
Cohesion: 0.13
Nodes (20): emits_two_flat_ground_quads(), FloorAuraEffect, FloorAuraParams, FRAMES_PER_SECOND, GROUND_LIFT, LV99_BLUE, LV99_GREEN, MAP_PIKA (+12 more)

### Community 296 - "effects glasswall"
Cohesion: 0.12
Nodes (21): alpha_fades_in_from_zero(), ctx(), declares_safetywall_str_overlay(), emits_four_walls_forming_a_box(), FRAMES_PER_SECOND, GlasswallEffect, render_ctx(), STR_OVERLAY (+13 more)

### Community 297 - "game keybinding"
Cohesion: 0.13
Nodes (8): defaults_lookup_conflict_and_reserved(), display_key(), EmotionKeys, is_function_key(), is_printable_key(), KeyBindings, KeyChord, DirtyBindings

### Community 298 - "game skill"
Cohesion: 0.15
Nodes (12): add_skill_clamps_selected_level_on_update(), add_skill_inserts_or_updates(), decrement_and_increment_use_level(), make_skill(), selected_level_defaults_to_learned(), set_and_query_skills(), SkillData, SkillList (+4 more)

### Community 299 - "renderer font_atlas"
Cohesion: 0.13
Nodes (17): accented_latin_is_rasterized_not_question_mark(), atlas(), atlas_contains_all_ascii_printable(), bold_ascii_is_packed_and_heavier(), bold_char(), BOLD_FONT, BOLD_PUA_BASE, CJK_FONT (+9 more)

### Community 300 - "effects icewall"
Cohesion: 0.12
Nodes (19): ALPHA, Blade, BLADE_COUNT, cell_sprouts_three_tall_randomly_rotated_blades_and_persists(), draws(), HEIGHT, IceWallEffect, position_hash() (+11 more)

### Community 301 - "effects callzone"
Cohesion: 0.13
Nodes (20): alpha_curve_fades_in_holds_then_fades_out(), CallzoneEffect, dies_after_total_duration(), draws(), FADE_IN_FRAMES, FADE_OUT_FRAMES, FRAMES_PER_SECOND, GROUND_OFFSET_Y (+12 more)

### Community 302 - "effects dragonsmoke"
Cohesion: 0.14
Nodes (19): ctx(), dead_puffs_are_reaped(), DragonsmokeEffect, EMIT_PERIOD_S, FADE_OUT_START_FRACTION, FRAMES_PER_SECOND, MIN_DIR_DISTANCE, positions() (+11 more)

### Community 303 - "effects saintwing"
Cohesion: 0.13
Nodes (21): ALPHA_BASE, alpha_ramps_toward_bright_tip_feathers(), COLOR_BRIGHT, COLOR_DIM, DISTANCE, emits_twenty_feather_quads(), FEATHERS_PER_WING, flap_animates_lower_feather_geometry() (+13 more)

### Community 304 - "effects squarebody"
Cohesion: 0.14
Nodes (16): Config, FPS, jitter6(), KICK_LIFT_PX, KICKED, kicked_total_duration_ms(), kickedbody_lifts_then_settles_with_two_hit_sounds(), Kind (+8 more)

### Community 305 - "game accessory_table"
Cohesion: 0.09
Nodes (11): BUILTIN_ACCESSORY_TABLE, BUILTIN_NAME_TABLE, accessory_suffixes_are_normalized(), keys(), normalized_names_match_the_snapshot(), SNAPSHOT, SNAPSHOT_FILE, ACCESSORY_ID_PATHS (+3 more)

### Community 306 - "formats model"
Cohesion: 0.08
Nodes (24): MemberType, ArrayOfReferences, BinormalInt16, BinormalInt8, EmptyReference, End, Inline, Int16 (+16 more)

### Community 307 - "formats mixcrypt"
Cohesion: 0.14
Nodes (24): apply_decryption(), bit_swap(), decrypt_file(), decrypt_filename(), des_block_decrypt_produces_expected_output(), DES_BLOCK_LEN, des_decrypt_block(), ENCRYPTED_HEADER_LEN (+16 more)

### Community 308 - "renderer rsm_anim"
Cohesion: 0.15
Nodes (21): RotKeyframe, advance_motion(), ANIM_TICKS_PER_SECOND, ANIM_TYPE_LOOP, ANIM_TYPE_ONCE, ANIM_TYPE_STATIC, DEFAULT_ANIM_SPEED, DEFAULT_ANIM_TYPE (+13 more)

### Community 309 - "game keybinding"
Cohesion: 0.08
Nodes (24): HotkeyAction, .ALL, CycleMinimap, MercenaryFollow, SitStand, ToggleBasicInfo, ToggleCart, ToggleChatRoomCreate (+16 more)

### Community 310 - "game builtin_maps"
Cohesion: 0.21
Nodes (18): corrupt_new_1_1_falls_back_to_prontera(), corrupt_sources_register_nothing(), existing_tanthu_rsw_is_left_untouched(), falls_back_to_prontera_texture(), first_texture(), gnd_with_texture(), new_1_1_wins_over_prontera(), no_source_gnd_registers_nothing_and_does_not_panic() (+10 more)

### Community 312 - "effects bottom_light"
Cohesion: 0.16
Nodes (18): BASIC_ANGLE_DEG, BottomLightEffect, BottomLightParams, cone_rotates_over_time(), draws(), E_DIVISION, ETERNALCHAOS, eternalchaos_emits_twenty_additive_segments_arched_around_master() (+10 more)

### Community 313 - "formats lub"
Cohesion: 0.23
Nodes (15): LubError, BadConstant, NotACompiledChunk, TypeError, UnexpectedEof, UnsupportedLayout, UnsupportedVersion, read_code() (+7 more)

### Community 314 - "renderer queue"
Cohesion: 0.12
Nodes (15): BlendKind, Additive, Alpha, Multiply, Raw, d3d_blend_to_wgpu(), maps_known_d3d_factors(), unknown_factor_falls_back_to_one() (+7 more)

### Community 315 - "client chat"
Cohesion: 0.10
Nodes (6): action_failure_notice(), action_failure_notice_names_the_ammunition_of_the_job(), App, known_notices_resolve_and_the_rest_stay_silent(), SKILL_MSG_COLOR, skill_msg_line()

### Community 316 - "game pet"
Cohesion: 0.10
Nodes (17): PetProperty, ACT_KEYS, decode_pet_talk(), encode_pet_talk(), feed_cycle_updates_hunger_and_intimacy(), HUNGER_KEYS, PET_STATE_ACCESSORY, PET_STATE_HUNGER (+9 more)

### Community 317 - "game event"
Cohesion: 0.10
Nodes (11): App, StoragePasswordOutcome, ChangeFailed, ChangeOk, CheckFailed, CheckOk, LockedOut, StoragePasswordPrompt (+3 more)

### Community 318 - "effects bottom_out"
Cohesion: 0.16
Nodes (17): BottomOutEffect, BottomOutParams, CELL_COUNT, cell_pulses_through_full_cycle_with_y_drift_during_fade(), CellState, CYCLE_LENGTH_FRAMES, draws(), FADE_THRESHOLD_FRAMES (+9 more)

### Community 319 - "effects portal_wind"
Cohesion: 0.13
Nodes (22): BIGPORTAL_WIND, BIGPORTAL_WIND2, DISTANCE_JITTER_FRACTION, FRAMES_PER_SECOND, mgdef(), MGDEF1, MGDEF2, MGDEF3 (+14 more)

### Community 320 - "effects tarot_card"
Cohesion: 0.20
Nodes (15): breathes_grows_then_shrinks(), card(), card_tracks_a_moving_target_via_set_position(), CARD_WIDTH, CARD_Y_OFFSET, CLOCK_INDEX, fades_in_holds_then_out_and_dies(), FRAMES_PER_SECOND (+7 more)

### Community 321 - "effects texture_falling"
Cohesion: 0.18
Nodes (16): builds_a_fading_trail_of_up_to_four_stamps(), draws(), fades_in_then_out_and_dies(), FallingTrailEffect, FPS, lead_descends_from_above_toward_the_anchor(), Params, render_ctx() (+8 more)

### Community 322 - "game show_digit"
Cohesion: 0.14
Nodes (16): a_static_value_reads_as_a_clock_and_expires_after_five_seconds(), DIGIT_STEP, DigitQuad, FAST_TICK, SEPARATOR_ACTION, ShowDigitClock, ShowDigitMode, CountDown (+8 more)

### Community 323 - "ui-component hotkey_bar"
Cohesion: 0.17
Nodes (12): a_fixed_level_skill_keeps_its_saved_level_but_casts_at_the_learned_one(), an_item_hotkey_survives_the_server_reindexing_the_inventory(), an_unlearned_or_passive_skill_stays_saved_but_off_the_bar(), battle_mode_rows_trigger_on_the_physical_key(), dropping_mercenary_skill_assigns_and_persists_slot(), executing_a_companion_skill_hotkey_commands_the_companion(), fits_hotkey_bar(), HotkeyBarWindow (+4 more)

### Community 324 - "game cast_scope"
Cohesion: 0.13
Nodes (15): CastMark, Lockon, Scope, a_scope_sits_on_its_cell_and_spins_and_pulses_until_the_cast_ends(), ALPHA_SWING, BASE_ALPHA, CastScope, FRAMES_PER_SECOND (+7 more)

### Community 326 - "game sound"
Cohesion: 0.16
Nodes (9): DEFAULT_MAX_DIST, DEFAULT_MIN_DIST, ResolvedSound, same_wave_collapses_to_its_loudest_and_silence_is_dropped(), SoundQueue, SoundRequest, SoundSource, Ui (+1 more)

### Community 327 - "game character"
Cohesion: 0.14
Nodes (9): dual_wield_look_survives_an_emptied_inventory(), exp_gain_percentage_follows_the_next_level_requirement(), init_from_info_populates_zeny_from_char_select(), parameter_changed_updates_stats_and_returns_speed(), permanent_tick_sentinel_never_expires(), shield_look_is_kept_when_the_off_hand_is_not_a_weapon(), staged_trade_item_leaves_the_inventory_and_frees_its_slot(), status_changed_updates_base_stats() (+1 more)

### Community 328 - "audio mixer"
Cohesion: 0.21
Nodes (12): BGM_FADE_SECS, bgm_fade_swaps_track(), bgm_loops(), channel_gains(), finished_voice_is_reused(), MixerCore, mono_sfx_mixed_into_both_channels(), NUM_SFX_VOICES (+4 more)

### Community 329 - "effects bottom_landprotector"
Cohesion: 0.19
Nodes (18): BottomLandProtectorEffect, BottomLandProtectorParams, corner_radius(), draws(), FRAMES_PER_SECOND, GROUND_Y_OFFSET, LA, la_emits_one_horizontal_square_above_master_feet() (+10 more)

### Community 330 - "effects peong_up"
Cohesion: 0.16
Nodes (15): billboards(), FRAMES_PER_SECOND, Particle, PARTICLE_COUNT, particles_rise_and_effect_dies(), PEONG_TEXTURE, PEONGUP, PeongUpEffect (+7 more)

### Community 331 - "effects waterball"
Cohesion: 0.13
Nodes (15): column_holds_over_the_caster_climbing_and_cycling_its_frames(), draw(), DURATION_FRAMES, FPS, FRAMES_PER_TEX, render_ctx(), RISE, SIZE (+7 more)

### Community 332 - "formats spr"
Cohesion: 0.19
Nodes (14): Color, PalFile, parse_palette_roundtrip(), apply_palette_transparent_and_magenta(), decompress_indexed(), override_palette_changes_indexed_sprite_colors(), parse_minimal_spr_v2_1_with_rle(), RgbaImageData (+6 more)

### Community 333 - "game banner"
Cohesion: 0.13
Nodes (11): banner_advances_through_phases_and_drains(), BannerRender, BannerState, HALF_WIDTH_MAX, OPEN_SPEED, Phase, Idle, Opening (+3 more)

### Community 334 - "game damage_number"
Cohesion: 0.22
Nodes (7): a_critical_burst_backs_its_total_with_a_smaller_plate(), build_damage_number_entries(), CriticalBackdrop, DamageNumber, DamageNumberRenderData, DamageNumberRenderEntry, lateral_quadrant()

### Community 335 - "game scheduled_hit"
Cohesion: 0.18
Nodes (12): a_dual_wield_trails_its_off_hand_blow_behind_the_bunched_main_hand(), DamageMessage, Attacked, AttackedMultiHit, AttackedNoMotion, DOUBLE_ATTACK_TERM, drain_ready_returns_events_at_or_before_now(), multi_hit_scheduling_distributes_hits() (+4 more)

### Community 336 - "renderer screen_distortion"
Cohesion: 0.12
Nodes (6): AMPLITUDE, PHASE_STEP_DEG, RippleUniform, SceneTarget, ScreenDistortion, SPAN_DEG

### Community 337 - "ui-component char_create_window"
Cohesion: 0.14
Nodes (3): CharCreateWindow, push_color_quad(), push_quad()

### Community 338 - "src controls"
Cohesion: 0.10
Nodes (17): map_key_press(), OverlayMode, Full, Grid, Hover, None, ViewerAction, CloseInfoPanel (+9 more)

### Community 339 - "game day_night"
Cohesion: 0.16
Nodes (7): Schedulers, EFST_SKE, dark_map_never_brightens_or_oscillates(), DayNightState, FADE_RATE_PER_SEC, night_decays_rg_recovers_and_survives_map_change(), NIGHT_FLOOR

### Community 340 - "client production"
Cohesion: 0.10
Nodes (15): MSI_CANT_MAKE_ITEM, MSI_ITEM_IDENTIFY_FAIL, MSI_ITEM_IDENTIFY_SUCCEESS, MSI_ITEM_REFINE_FAIL, MSI_ITEM_REFINE_FAIL_LEVEL, MSI_ITEM_REFINE_FAIL_MATERIAL, MSI_ITEM_REFINE_SUCCEESS, MSI_ITEM_REFINING_FAIL (+7 more)

### Community 341 - "ai engine"
Cohesion: 0.14
Nodes (11): CommandKind, AttackArea, AttackObject, Follow, Hold, Move, Patrol, SkillArea (+3 more)

### Community 342 - "effects jumpbody"
Cohesion: 0.15
Nodes (10): BodyVertical, FPS, jumpbody_rises_after_frame_35_then_climbs_offscreen_until_deleted(), JumpBodyEffect, Kind, High, Land, landbody_drops_in_fades_in_and_spins() (+2 more)

### Community 343 - "effects cloud_projectile"
Cohesion: 0.19
Nodes (15): alattack_orb_is_yellow_vs_tanji_blue(), CloudProjectileEffect, draws(), flies_toward_target_with_fading_trail(), invisible_during_spawn_delay_then_emits_orb(), lead(), orbs(), render_ctx() (+7 more)

### Community 344 - "effects fireivy"
Cohesion: 0.16
Nodes (15): dies_on_reaching_target(), DURATION_FRAMES, FIREIVY_TEXTURE, FireivyEffect, FPS, pos(), render_ctx(), SIZE (+7 more)

### Community 345 - "effects quakebody"
Cohesion: 0.21
Nodes (13): dies_after_total_frames_and_emits_no_primitives(), FPS, jitter(), Params, QUAKEBODY, QUAKEBODY2, QUAKEBODY3, quakebody3_jitters_each_edge_independently_only_in_its_window() (+5 more)

### Community 346 - "formats gr2"
Cohesion: 0.16
Nodes (16): apply_fixups(), crc32(), FIXUP_SIZE, Gr2Container, HEADER_SIZE, MAGIC_FF6_LE, MAGIC_FF7_LE, OODLE_TAIL_PAD (+8 more)

### Community 347 - "renderer graffiti"
Cohesion: 0.17
Nodes (16): a_long_word_wraps_onto_the_next_row(), ALPHABET_TEXTURE, atlas(), blit(), CANVAS, compose(), first_row_y(), glyph() (+8 more)

### Community 348 - "game skill"
Cohesion: 0.17
Nodes (10): ItemSkill, ItemSkills, MSI_USESKILL_FAIL_NEED_ITEM, only_a_lone_random_entry_on_teleport_is_answered_automatically(), skill_failure_msg_id(), skill_failure_msg_id_maps_every_reachable_cause(), skill_needs_talkbox(), TALKBOX_MESSAGE_MAX_LEN (+2 more)

### Community 349 - "client companion"
Cohesion: 0.18
Nodes (7): App, companion_skills(), friend_class_of(), motion_from_state(), skill_range(), homunculus_type_index(), mercenary_type_index()

### Community 350 - "ui-core context"
Cohesion: 0.15
Nodes (4): DOUBLE_CLICK_DISTANCE, DOUBLE_CLICK_THRESHOLD_MS, pasted_text_fills_focused_input_and_drops_newlines(), UiContext

### Community 351 - "effects cloud_projectile"
Cohesion: 0.17
Nodes (9): Phase, Homing, Outbound, Overshoot, Return, Projectile, rotate_toward(), Spark (+1 more)

### Community 352 - "effects ground_sample"
Cohesion: 0.18
Nodes (15): ALPHA, dies_after_total_duration(), draws(), emits_one_world_quad_lying_flat_on_xz_at_caster_y(), FRAMES_PER_SECOND, GroundSampleEffect, HALF_SIZE, quad_corners_rotate_around_center_each_frame() (+7 more)

### Community 353 - "effects slash"
Cohesion: 0.11
Nodes (17): ALPHA_DIVISOR, ALPHA_FADE_PER_FRAME, ALPHA_PER_FRAME, DISTANCE_INIT, EMITTERS_PER_SET, FADE_START_RADIUS, FRAMES_PER_SECOND, RADIUS_INIT (+9 more)

### Community 354 - "game entity"
Cohesion: 0.12
Nodes (16): AUTOCOUNTER_SECS_PER_LEVEL, channel_params(), ChannelParams, is_kn_autocounter(), player_in_autocounter(), EntityState, Attacking, Casting (+8 more)

### Community 355 - "game effects"
Cohesion: 0.20
Nodes (10): AMBIENT_KEY_BASE, AmbientEffectScheduler, AmbientEmitter, far_camera_emits_nothing(), make_gnd(), make_rsw(), make_rsw_with_emit_speed(), make_rsw_with_params() (+2 more)

### Community 356 - "game level_aura"
Cohesion: 0.16
Nodes (18): EntityType, Homunculus, Mercenary, Monster, Npc, Player, aura_is_player_only_at_threshold_and_hidden_when_cloaked(), boss_aura_is_monster_only_and_hidden_when_cloaked() (+10 more)

### Community 357 - "game floor_item"
Cohesion: 0.15
Nodes (13): BLINK_CYCLE_TICKS, BLINK_FIRST_TICK, blink_runs_per_item_so_two_drops_are_out_of_phase(), drop_arc_rises_then_lands_after_420ms(), DROP_GRAVITY, DROP_LIFT, DROP_SPEED, dropped() (+5 more)

### Community 358 - "ui-component colors"
Cohesion: 0.12
Nodes (18): BLACK, BLUE, CYAN, CYAN_LIGHT_WITH_SHADOW, CYAN_WITH_SHADOW, GREEN, GREEN_WITH_SHADOW, MAGENTA (+10 more)

### Community 359 - "effect-viewer-hot Cargo"
Cohesion: 0.35
Nodes (19): effect-viewer-hot, ragnarok-ai, ragnarok-asset-names, ragnarok-audio, ragnarok-client, ragnarok-effects, ragnarok-formats, ragnarok-game (+11 more)

### Community 360 - "ui-core state"
Cohesion: 0.16
Nodes (6): drag_active(), release_window_drag_when_mouse_is_up(), WindowState, different_types_on_same_id_are_independent(), state_persists_across_calls(), StateCache

### Community 361 - "game star_gladiator"
Cohesion: 0.15
Nodes (14): ELEC, every_result_code_maps_to_its_message(), FEEL_PLACE_CONFIRM_MSG, HATE, star_notice(), StarNotice, StarSubject, FeelPlace (+6 more)

### Community 362 - "audio decode"
Cohesion: 0.16
Nodes (8): decode(), decode_probe(), DecodeError, decodes_and_resamples_wav(), rejects_garbage(), resample(), riff_data_chunk(), wav_pcm16()

### Community 363 - "game monster_info"
Cohesion: 0.15
Nodes (8): builds_labelled_rows_and_nine_coloured_resistances(), ELEMENT_COLORS, LABEL, MonsterInfo, RACE_NAMES, RESISTANCE_LABELS, row(), VALUE

### Community 364 - "effects particle_up"
Cohesion: 0.17
Nodes (17): FLASH_END, FLASH_FADE_START, FLASH_SWELL, FRAMES_PER_SECOND, HATED, HATED2, HEAL_MOTE, HPTIME (+9 more)

### Community 365 - "effects particle_up"
Cohesion: 0.20
Nodes (9): billboards(), hated_pairs_its_motes_with_a_blue_body_flash_that_swells_then_fades(), Particle, particles_rise_and_effect_eventually_dies(), ParticleUpEffect, rgb(), Rng, spawns_bursts_and_tints_each_variant() (+1 more)

### Community 366 - "effects spinedbody"
Cohesion: 0.18
Nodes (10): FPS, ROLL_BODY_TIME, SpinConfig, SPINEDBODY, SPINEDBODY2, spinedbody2_is_delayed_and_slower(), spinedbody_rolls_immediately_at_double_speed(), SpinedBodyEffect (+2 more)

### Community 367 - "effects temp_result"
Cohesion: 0.24
Nodes (11): banner(), breathes_grows_into_view_then_shrinks_out(), fades_in_holds_then_out_and_dies(), FRAMES_PER_SECOND, ok_and_fail_differ_in_texture_and_aspect(), TEMP_FAIL, TEMP_OK, TempResultEffect (+3 more)

### Community 368 - "game chat_command"
Cohesion: 0.11
Nodes (17): COMMAND_HELP, help_is_not_shadowed_by_emote(), parse_volume(), parses_commands_args_and_emotes(), parses_companion_ai_tabs(), parses_rankings_and_pk(), parses_volume_clamped_and_toggles(), parses_whisper_guild_and_unsupported() (+9 more)

### Community 369 - "game damage_number"
Cohesion: 0.20
Nodes (10): a_multi_hit_keeps_every_blow_and_one_running_total(), a_players_miss_is_red_a_monsters_stays_white(), a_single_skill_hit_is_white_on_a_monster_and_red_on_a_player(), clear_drops_all_numbers(), combat_hidden_suppresses_damage_but_keeps_miss_and_heal(), combo_replaces_previous_combo_on_same_entity(), DamageNumberManager, expired_numbers_removed_on_update() (+2 more)

### Community 370 - "renderer ground_proxy"
Cohesion: 0.11
Nodes (5): GroundProxyRenderer, HALF_SIZE, ProxyVertex, .ATTRIBS, .LAYOUT

### Community 371 - "renderer ui_renderer"
Cohesion: 0.14
Nodes (5): INITIAL_INDEX_CAPACITY, INITIAL_VERTEX_CAPACITY, UiDrawCommand, UiRenderer, UiUniforms

### Community 373 - "ui-component hotkey_bar"
Cohesion: 0.20
Nodes (12): adding_a_row_does_not_move_slot_zero(), Bench, dragging_the_handle_down_removes_rows_but_keeps_one(), dragging_the_handle_up_adds_rows_up_to_the_maximum(), one_slow_drag_follows_the_pointer_up_and_back_down(), row_zero_is_the_bottom_row_and_the_second_row_sits_above_it(), slot_center(), the_bar_cannot_be_dragged_away() (+4 more)

### Community 374 - "ui-component vending_setup_window"
Cohesion: 0.16
Nodes (3): collect_items_only_returns_priced_staged_slots(), place_item_ignores_duplicate_index_and_occupied_slot(), VendingSetupWindow

### Community 375 - "game arrow"
Cohesion: 0.16
Nodes (5): arrow_shower_cells(), arrow_shower_rains_the_aimed_cell_then_its_eight_neighbours(), ArrowProjectile, flight_secs_for_cell_distance(), stays_hidden_then_zips_from_shooter_to_target()

### Community 376 - "network connection"
Cohesion: 0.12
Nodes (3): greeting_stream(), ZC_AID_PACKET_ID, zone_greeting_frames_whatever_form_the_aid_takes()

### Community 377 - "ai engine"
Cohesion: 0.12
Nodes (16): AiState, Attack, AttackAreaCmd, AttackObjectCmd, Chase, Follow, FollowCmd, HoldCmd (+8 more)

### Community 378 - "asset-names romanize"
Cohesion: 0.17
Nodes (14): FINAL, FIRST_SYLLABLE, INITIAL, is_hangul_syllable(), LAST_SYLLABLE, MEDIAL, romanize(), romanize_syllable() (+6 more)

### Community 379 - "effects effect_queue"
Cohesion: 0.12
Nodes (16): ProjectileFlight, AtTarget, ConstantSpeed, FixedFrames, .FPS, PROJECTILE_FLIGHT, PROJECTILE_FLIGHT, PROJECTILE_FLIGHT (+8 more)

### Community 380 - "effects heal"
Cohesion: 0.20
Nodes (10): absorbspirits_emits_four_blue_additive_rings_that_grow_in(), ec_speed(), entry2_pulses_height_up_then_back_to_zero(), HealEffect, render_ctx(), rings(), RingSlot, sin_deg() (+2 more)

### Community 381 - "game map_position_table"
Cohesion: 0.19
Nodes (7): lookup_accepts_any_map_name_form(), MAP_POSITION_PATH, MapPositionTable, parses_rows_and_skips_header_lines(), SAMPLE, WorldMapRect, packed_windows_never_overlap_and_stay_on_screen()

### Community 382 - "game entity"
Cohesion: 0.12
Nodes (14): EntityCategory, Cart, Homunculus, Invisible, Mercenary, Monster, Npc, Pet (+6 more)

### Community 383 - "ui-component login_window"
Cohesion: 0.18
Nodes (9): clicking_keep_checkbox_toggles_state(), enter_with_credentials_emits_request_login(), enter_with_empty_fields_does_nothing(), LoginFocus, Password, Username, LoginWindow, make_ctx() (+1 more)

### Community 384 - "ui-component head_board"
Cohesion: 0.18
Nodes (13): grf_texture_paths(), draw_board(), grf_texture_paths(), VENDING_ICON_TEX, board_rect(), board_sits_centered_above_owner_head(), BOARD_W, draw_board() (+5 more)

### Community 385 - "ui-component warp_list_window"
Cohesion: 0.17
Nodes (5): Destination, display_name(), enter_confirms_selected_destination_with_raw_name(), escape_sends_cancel(), WarpListWindow

### Community 386 - "game emotion"
Cohesion: 0.20
Nodes (14): act_with(), DEFAULT_FRAME_MS, default_shortcut_commands(), default_shortcuts_are_first_ten_emotes(), e(), emote_duration(), emote_duration_is_one_pass_of_its_own_action(), emote_sprite_action() (+6 more)

### Community 387 - "game gm"
Cohesion: 0.14
Nodes (7): App, GmStatus, manner_given_line(), MANNER_POINT_STEP, manner_result_line(), MANNER_TYPE_MINUS, MANNER_TYPE_PLUS

### Community 388 - "client game_state"
Cohesion: 0.35
Nodes (10): camera_env_capture_before_first_map_is_noop(), camera_env_capture_stores_into_current_environment(), camera_env_first_entry_indoor_uses_indoor_slot(), camera_env_first_entry_restores_persisted_view_not_default(), camera_env_indoor_to_outdoor_saves_indoor_slot(), camera_env_outdoor_to_indoor_saves_outdoor_slot(), camera_env_reentry_same_environment_keeps_current_zoom(), camera_persist_cycle_restores_zoom_after_restart() (+2 more)

### Community 390 - "effects venomdust2"
Cohesion: 0.12
Nodes (14): ALPHA_PEAK, ALPHA_RAMP_FRAMES, ALPHA_START, DUST_LIFT, DUST_SPRITE, FADE_START, FRAMES_PER_SECOND, MOTES_PER_TICK (+6 more)

### Community 391 - "asset-names dictionary"
Cohesion: 0.22
Nodes (12): err(), rejects_duplicate_keys(), rejects_duplicate_values(), rejects_empty_key(), rejects_empty_value(), rejects_entries_outside_words_table(), rejects_key_that_is_not_pure_hangul(), rejects_malformed_lines_with_a_line_number() (+4 more)

### Community 392 - "effects begin_asura"
Cohesion: 0.25
Nodes (9): base_emits_rings_and_six_phrase_glyphs(), BeginAsuraEffect, billboards(), elemental_emits_mapped_glyph_texture(), glyph_ramps_holds_then_fades_and_dies(), group_two_lags_behind_group_one(), render_ctx(), screen_right() (+1 more)

### Community 393 - "effects heal"
Cohesion: 0.12
Nodes (15): ABSORBSPIRITS, BIGPORTAL, BIGPORTAL2, ENTRY2, EXIT2, HEAL, HEAL2, HEAL4 (+7 more)

### Community 394 - "effects slash"
Cohesion: 0.28
Nodes (10): alpha_ramps_in_then_out_and_effect_dies(), blade_grows_outward_and_rises(), draws(), eight_blades_three_slices_each(), middle_slice_brighter_than_outer_slices(), quad(), render_ctx(), SlashEffect (+2 more)

### Community 395 - "effects warp_zone"
Cohesion: 0.24
Nodes (15): base_disc_respawns_each_cycle(), burst_inner_ring_is_untinted_and_lifts_off_floor(), burst_variant_dies_after_subprimitives_finish(), burst_variant_stops_spawning_after_duration(), count_base(), count_inner(), count_sparkles(), disc_center_y() (+7 more)

### Community 396 - "effects radial_emitter"
Cohesion: 0.23
Nodes (6): active_yields_alive_slots_in_order_and_carries_state(), RADIAL_EMITTER_DIVISION, RADIAL_EMITTER_SLOTS, RadialEmitter, RadialEmitterSlot, tick_advances_alive_and_leaves_dormant()

### Community 397 - "network connection"
Cohesion: 0.17
Nodes (7): a_trailing_partial_packet_does_not_hold_back_the_complete_ones(), carries_secret(), Connection, hc_delete_char_cancel_truncated_does_not_panic(), is_muted_packet(), msg_state_change_truncated_no_panic(), split_packets_are_held_until_complete()

### Community 398 - "ui-component account"
Cohesion: 0.23
Nodes (13): assert_uv(), background_vertices(), cover_uv(), cover_uv_crops_4_3_on_16_9_vertically(), cover_uv_crops_wide_texture_horizontally(), cover_uv_invalid_sizes_fall_back_to_full(), cover_uv_same_aspect_is_full(), draw_background() (+5 more)

### Community 399 - "ui-component character_info_window"
Cohesion: 0.15
Nodes (5): a_closed_window_emits_nothing_and_takes_no_pointer(), CharacterInfoWindow, escape_is_claimed_only_while_open_and_closes_the_window(), open_is_idempotent(), starts_closed_and_toggle_opens_then_closes_it()

### Community 400 - "game poptip"
Cohesion: 0.18
Nodes (7): Broadcast, FADE_SECS, MAX_ITEMS, poptip_dedupes_caps_and_expires(), PoptipItem, PoptipStack, SOLID_SECS

### Community 403 - "formats lub"
Cohesion: 0.20
Nodes (6): Encoding, execute(), Key, Number, Str, UnsupportedOpcode

### Community 404 - "game cooldown"
Cohesion: 0.30
Nodes (6): cooldown_expires_after_duration(), CooldownTracker, global_cooldown_blocks_all_skills(), per_skill_cooldown_does_not_block_other_skills_end_to_end(), remaining_secs_returns_max_of_global_and_skill(), set_cooldown_extends_but_does_not_shorten()

### Community 405 - "game damage_number"
Cohesion: 0.14
Nodes (12): DamageNumberType, Combo, ComboFinal, Critical, EffectNumber, Enemy, Heal, Lucky (+4 more)

### Community 406 - "game map_cloud_table"
Cohesion: 0.22
Nodes (13): background_colours_split_the_blue_maps_and_leave_the_rest_black(), map_background_color(), MAP_BACKGROUNDS, map_cloud_effect(), MAP_CLOUDS, map_stem(), resolves_each_variant_and_ignores_case_path_and_extension(), SKY_DEEP_BLUE (+5 more)

### Community 407 - "game msg_string_table"
Cohesion: 0.19
Nodes (7): format_fills_placeholders_in_order_and_keeps_missing_ones(), indexes_are_zero_based_across_crlf_lines(), MSG_STRING_PATH, MsgStringTable, MSI_CANNOT_PARTYCALL, MSI_NO_PARTYMEM_ON_THISMAP, substitute()

### Community 408 - "ui-component quest_tracker"
Cohesion: 0.30
Nodes (15): QuestObjective, has_no_lines_without_an_active_quest(), lists_the_first_three_active_quests_in_log_order(), log(), objective(), objective_text(), quest(), row() (+7 more)

### Community 409 - "ui-component character_info_window"
Cohesion: 0.32
Nodes (15): a_stat_costing_more_than_the_points_left_has_no_raise_button(), a_stat_without_a_cost_has_no_raise_button(), agi_raises_with_status_id_14_once_affordable(), an_open_window_keeps_a_click_on_its_body_from_the_world(), Built, click(), click_with(), each_raise_button_requests_one_point_of_its_stat() (+7 more)

### Community 412 - "game mob_info"
Cohesion: 0.18
Nodes (5): job_class_name(), known_classes(), unknown_class(), MobInfo, parses_the_shapes_the_server_sends()

### Community 413 - "effects portal_wind"
Cohesion: 0.25
Nodes (13): ctx(), draws(), mgdef_body_tint_window_is_frames_5_to_25(), mgdef_funnel_scales_with_nlevel_and_tints_the_wind(), portal4_four_narrow_cones_at_90_offsets(), portal4_windstorm_opens_then_fades(), portal4_windwalk_sfx_drained_once(), portal5_yellow_body_light_window_and_no_sfx() (+5 more)

### Community 415 - "game quest_display_table"
Cohesion: 0.23
Nodes (5): QuestDisplay, DEFAULT_ICON, DEFAULT_IMAGE, PATH, QuestDisplayTable

### Community 416 - "game skill_tree_table"
Cohesion: 0.25
Nodes (9): job_skill_tabs_knight(), job_skill_tabs_unknown_defaults_to_novice(), parse_mage_tree_with_multiple_prereqs(), parse_multiple_jobs(), parse_skill_tree_view(), parse_swordsman_tree(), SKILL_TREE_PATH, SkillTreeEntry (+1 more)

### Community 417 - "game item"
Cohesion: 0.16
Nodes (10): CARD0_CREATE, CARD0_FORGE, FORGE_ELEMENT_ITEMS, InventoryTab, Equip, Etc, Usable, item_tab() (+2 more)

### Community 418 - "ui-component hotkey_bar"
Cohesion: 0.34
Nodes (11): a_skill_popup_taller_than_the_room_above_the_bar_stops_at_the_screen_top(), bar_rect(), qa_a_bar_taller_than_the_screen_keeps_the_popup_at_the_top(), qa_a_bottom_row_popup_clears_every_row_of_a_tall_bar(), qa_every_row_under_a_top_row_popup_takes_clicks_on_a_tall_screen(), qa_the_close_button_follows_a_popup_that_fit_below(), qa_the_reserved_bottom_strip_covers_a_one_row_bar(), row_y() (+3 more)

### Community 420 - "audio attenuation"
Cohesion: 0.27
Nodes (8): attenuate(), DEFAULT_MAX_DIST, DEFAULT_MIN_DIST, dy_acts_as_volume_knob(), inverse_distance_clamped(), diagonal_is_partially_panned(), pan(), pan_follows_the_listener_right_axis()

### Community 421 - "internal asset-naming"
Cohesion: 0.24
Nodes (11): dictionary.toml translations, English asset naming, rename and normalize function, Resource-name table rewriting, Effect and map stress testing, Puffin profiling feature, Development viewer tools, GRF audit tools verify prune merge (+3 more)

### Community 422 - "effects buckets"
Cohesion: 0.33
Nodes (8): main(), print_group(), print_group_owned(), buckets_are_disjoint(), classifies_known_examples(), is_custom_bucket(), is_hybrid(), is_noop_bucket()

### Community 423 - "effects coldhit"
Cohesion: 0.32
Nodes (8): ColdHitEffect, count_tex(), dies_after_duration(), draws(), emits_nine_needles_and_a_smoke_cluster(), first_shard(), run_to(), shards_extend_then_fade_out()

### Community 425 - "game chat_command"
Cohesion: 0.15
Nodes (13): BreakGuild, CheckStatus, Emote, GuildChat, InviteParty, MakeGuild, MakeParty, Ranking (+5 more)

### Community 426 - "game entity"
Cohesion: 0.36
Nodes (8): ailment_expiry_only_for_timed_jx_icons(), ailment_icon_self_expires(), ailment_refresh_replaces_expiry(), assert_cell_walk_takes(), efst_stat_down_adjusts_walk_speed(), stale_on_after_off_self_heals(), walk_speed_slow_and_stat_down_match_server(), walker()

### Community 427 - "game minimap_mark"
Cohesion: 0.22
Nodes (5): MinimapMarkEntry, MinimapMarks, reusing_an_id_replaces_the_mark_and_its_colour(), timed_marks_expire_and_removals_are_by_id(), TIMED_SECS

### Community 428 - "renderer world_quad"
Cohesion: 0.33
Nodes (4): AlphaCurve, GammaSpace, Shaped, WorldQuadRenderer

### Community 429 - "src controls"
Cohesion: 0.15
Nodes (13): Scenario, All, CriticalHit, CriticalMultiHit, DualWield, Heal, LuckyDodge, Miss (+5 more)

### Community 430 - "src stress"
Cohesion: 0.21
Nodes (5): runner_reseeds_on_cadence_then_idles_after_stop(), StressRunner, StressTick, Idle, Reseed

### Community 431 - "profiling debug"
Cohesion: 0.24
Nodes (5): PACKET_TRACE, TRACE_EFFECTS, TRACE_INPUT, TRACE_SPRITE_SCALE, TRACE_TEXTURE_LOAD

### Community 432 - "client config"
Cohesion: 0.17
Nodes (3): BAR_BACKGROUND_COLOR, BAR_BORDER_COLOR, HexColor

### Community 433 - "game event"
Cohesion: 0.17
Nodes (7): App, SelfConfigKind, Call, HomunculusAutofeed, OpenEquipmentWindow, PetAutofeed, RefusePartyInvite

### Community 435 - "formats imf"
Cohesion: 0.26
Nodes (8): BODY_LAYER, HEAD_LAYER, ImfAction, ImfFile, ImfLayer, ImfMotion, layer_order_follows_body_priority(), synthetic()

### Community 436 - "internal rendering"
Cohesion: 0.20
Nodes (10): F11 entity bounds debug, Client crate layout, Client runtime architecture, Frame loop order, FrameInputs renderer boundary, Rendering pipeline, Two encoder pass order, Cell to world and facing frame mapping (+2 more)

### Community 437 - "internal architecture"
Cohesion: 0.24
Nodes (11): dispatch_packet decode to GameEvent, GameEvent vocabulary, GameState data model, In-game UI controller build_in_game_ui, Network thread and GameChannel bridge, on_session_change lifecycle owner, Adding a new window recipe, BuildCtx live state bundle (+3 more)

### Community 438 - "internal packets"
Cohesion: 0.18
Nodes (8): Junk-padding era packets, Packet struct naming convention, packets_db V RANGE bands, Packetver feature gates, Input pulse model and Escape routing, UI framework two-crate split, UI texture and font loading, rAthena test server packetver 20111102

### Community 440 - "resources normalize_props"
Cohesion: 0.35
Nodes (10): rename(), documented_examples_hold_with_the_builtin_dictionary(), HAND_WRITTEN, normalize_is_rename(), rename_composes_at_path_separators(), rename_is_idempotent(), result_has_no_backslash_space_or_uppercase(), result_is_always_ascii() (+2 more)

### Community 441 - "effects venomdust2"
Cohesion: 0.30
Nodes (7): emits_dust_on_a_five_frame_cadence(), live_set_stays_bounded_as_emitter_persists(), never_self_terminates(), particle_count(), render_ctx(), run_to(), VenomDust2Effect

### Community 442 - "formats fog_table"
Cohesion: 0.30
Nodes (7): FogEntry, FogTable, missing_entry_returns_none(), parse_basic_entries_and_lookup_lowercase(), parse_hex_color(), fog_table(), FOG_TABLE

### Community 444 - "game pet"
Cohesion: 0.21
Nodes (8): PetRoulette, roulette_spins_then_settles_on_result_then_closes(), RouletteState, Fail, Idle, Spinning, Success, slotmachine_act()

### Community 445 - "game ambient"
Cohesion: 0.24
Nodes (8): AmbientSoundScheduler, CHEAP_CULL, culls_when_far_beyond_range(), edge_point(), edge_point_hits_expected_face(), Emitter, fires_immediately_then_respects_cycle(), RANGE_CULL

### Community 446 - "ui-component hot_reload"
Cohesion: 0.21
Nodes (7): dylib_mtime(), find_dylib(), HotBuildFn, HotDestroyFn, HotGrfInitFn, HotLib, main()

### Community 448 - "game cursor"
Cohesion: 0.18
Nodes (4): PendingSkillTarget, Entity, Ground, SkillUnit

### Community 450 - "game item_description_table"
Cohesion: 0.27
Nodes (7): get_identified_description(), get_missing_returns_none(), get_unidentified_falls_back_to_identified(), IDENTIFIED_PATH, ItemDescriptionTable, make_table(), UNIDENTIFIED_PATH

### Community 451 - "game skill_use_level_table"
Cohesion: 0.29
Nodes (4): forcing_a_skill_adds_level_select_without_a_per_level_sp_column(), PATH, SkillUseLevelTable, supports_level_select_and_sp_lookup()

### Community 452 - "game pet"
Cohesion: 0.22
Nodes (6): HungerState, Hungry, Neutral, Satisfied, Stuffed, VeryHungry

### Community 453 - "game pet"
Cohesion: 0.20
Nodes (6): IntimacyState, Awkward, Cordial, Loyal, Neutral, Shy

### Community 454 - "profiling src"
Cohesion: 0.18
Nodes (6): __profile_dispatch!, profile_function!, profile_function_if!, profile_scope!, profile_scope_if!, Profiler

### Community 455 - "ui-component char_create_window"
Cohesion: 0.25
Nodes (7): color_cycle_wraps_both_ways(), compact_layout_make_emits_request(), head_cycle_wraps(), make_emits_request_with_stats(), make_with_empty_name_sets_error_and_no_event(), raising_a_stat_lowers_its_partner_and_holds_pair_sum(), stat_clamps_at_bounds()

### Community 456 - "ui-core key_layout"
Cohesion: 0.36
Nodes (4): KeyLabels, RESOLVED, resolved_layout_wins_over_the_us_name(), us_name()

### Community 457 - "src tables"
Cohesion: 0.31
Nodes (10): BYTE_ORDER_MARKS, english(), has_byte_order_mark(), Layout, Alias, Bgm, IdName, layout_of() (+2 more)

### Community 458 - "src viewer"
Cohesion: 0.27
Nodes (6): DEFAULT_GRF_PATH, DEFAULT_MAP, main(), parse_args(), parse_cell(), print_help()

### Community 459 - "game boss_info"
Cohesion: 0.27
Nodes (7): boss_info_line(), BossInfoKind, Alive, AliveAnnounced, Dead, NotOnMap, each_report_says_its_piece_and_a_position_refresh_says_nothing()

### Community 460 - "Features"
Cohesion: 0.20
Nodes (10): Blend buckets and depth model, Effect build batch dispatch path, EffectPrimitiveRegistry, ScreenDistortion hallucination post-process, Client TODO roadmap, Effect IDs 1 to 1050 coverage, Gameplay systems, Implemented features list (+2 more)

### Community 461 - "audio bgm_retry"
Cohesion: 0.27
Nodes (4): BGM_RETRY_INTERVAL, BgmRetry, clear_cancels_a_pending_retry(), retry_waits_for_the_full_interval_and_fires_once()

### Community 462 - "game repeat"
Cohesion: 0.38
Nodes (4): RepeatEntry, repeats_at_term_and_stops_by_name(), RepeatSoundScheduler, skips_tick_when_actor_gone()

### Community 463 - "game status_icon"
Cohesion: 0.31
Nodes (9): jx_debuff_icons_vietnamese(), jx_status_icons_vietnamese(), looks_up_buff_and_debuff_icons(), status_icon_info(), StatusCategory, Buff, Debuff, Toggle (+1 more)

### Community 464 - "renderer holder"
Cohesion: 0.20
Nodes (8): SpawnOutcome, Custom, CustomNotImpl, Noop, NoSpec, Spr, SprBurst, Str

### Community 465 - "game gr2_animation"
Cohesion: 0.39
Nodes (5): animation_poses_the_skeleton(), bind_pose_palette_undoes_the_initial_placement(), instances_sharing_one_asset_animate_independently(), load(), open_any_grf()

### Community 466 - "client config"
Cohesion: 0.53
Nodes (3): AccessibilityConfig, BarStyle, hp_bar_style()

### Community 467 - "profiling debug"
Cohesion: 0.28
Nodes (7): DebugConfig, init(), packet_trace(), PacketTrace, All, None, Unhandled

### Community 468 - "game ailment"
Cohesion: 0.22
Nodes (7): AssetHandles, AilmentOverlay, .ALL, Curse, Freeze, Sleep, Stun

### Community 469 - "ai tactics"
Cohesion: 0.31
Nodes (6): i32, SkillUse, Always, Never, OnceAtLevel, Times

### Community 470 - "effects magic_bolt"
Cohesion: 0.36
Nodes (6): Bolt, fire_sprays_particles_and_cycles_frames_ice_does_not(), MagicBoltEffect, quads(), render_ctx(), SprayParticle

### Community 471 - "effects magic_bolt"
Cohesion: 0.28
Nodes (7): bolt_count_tracks_hit_count_with_two_planes_each(), bolts_fall_from_above_onto_the_target(), cross(), norm(), quad_center(), step(), terminates_after_its_bolts_die()

### Community 472 - "effects slash"
Cohesion: 0.33
Nodes (4): KAIZEL, SlashParams, STOPEFFECT, SUPERANGEL_RING

### Community 473 - "formats damage_number"
Cohesion: 0.25
Nodes (7): DamageNumberQuad, TextureSource, Message, Number, build_damage_number_quads(), digit_pitch_scale(), digit_pitch_widens_with_the_viewport_aspect()

### Community 475 - "game skill_name_table"
Cohesion: 0.31
Nodes (4): display_name_falls_back_to_the_internal_id(), SKILL_NAME_PATH, SkillNameTable, table()

### Community 476 - "game doridori"
Cohesion: 0.31
Nodes (6): DoridoriTracker, .MAX_SPAN_MS, .MIN_SPAN_MS, five_flips_never_qualify_and_reset_clears_the_window(), only_a_burst_between_one_and_a_half_and_three_seconds_qualifies(), six_flips()

### Community 477 - "profiling server"
Cohesion: 0.31
Nodes (3): PORT, Profiler, start_puffin_viewer()

### Community 481 - "configuration"
Cohesion: 0.32
Nodes (8): config.json settings, custom options diverging from original, Fog scale multiplier, Keybindings and window state, Skip level 1 teleport warp menu, Texture filtering and sprite upscale, Window size handling, Window layout persistence

### Community 482 - "internal companion-ai"
Cohesion: 0.29
Nodes (7): AiContext in AiIntent out, Companion AI engine ragnarok-ai, companion_ai.json configuration, Companion behavior state machine, Companion skill casting and fail detection, Friend classes and kill-steal protection, Per-mob and PVP tactics tables

### Community 483 - "effects body_tint"
Cohesion: 0.25
Nodes (8): TintMode, AnimatedToBlue, Fixed, HitFlash, Pulse, RandomFlicker, Strobe, WhiteFlash

### Community 484 - "effects spec"
Cohesion: 0.50
Nodes (5): AlphaKeyframe, CurveParams, SprBurstParams, FIREFLY_ALPHA_KEYFRAMES, spr_burst_params()

### Community 485 - "formats pettalk"
Cohesion: 0.43
Nodes (3): atbash(), parses_nested_keys(), PetTalkTable

### Community 490 - "ui-component character_info_window"
Cohesion: 0.25
Nodes (7): a_zero_second_value_is_shown_as_plus_zero(), an_attribute_shows_its_bonus_only_when_there_is_one(), aspd_never_goes_below_zero(), attribute_value(), combat_lines(), combat_lines_use_the_status_formulas(), fmt_signed()

### Community 491 - "ui-component quest_tracker"
Cohesion: 0.46
Nodes (6): a_collapsed_panel_covers_only_its_header(), clicking_the_header_collapses_then_expands_without_events(), Harness, is_hidden_without_an_active_quest(), one_hunt(), the_rows_take_the_pointer_but_do_not_toggle()

### Community 493 - "audio mixer"
Cohesion: 0.33
Nodes (3): Pcm, CacheEntry, Voice

### Community 496 - "game book"
Cohesion: 0.43
Nodes (5): BookContent, DEFAULT_BG, falls_back_when_no_color_header(), parse_hex_color(), parses_bg_color_and_body_lines()

### Community 497 - "game progress_bar"
Cohesion: 0.38
Nodes (3): a_bar_fills_over_its_stated_duration(), a_zero_second_bar_still_has_a_duration_to_divide_by(), ProgressBar

### Community 498 - "network connection"
Cohesion: 0.33
Nodes (6): a_packet_ending_in_a_nested_struct_is_framed_whole(), frame_len_matches_what_parsing_consumes(), FrameLen, Incomplete, Known, Unusable

### Community 501 - "game event"
Cohesion: 0.33
Nodes (4): FameKind, Alchemist, Blacksmith, Taekwon

### Community 502 - "internal gr2-decoding"
Cohesion: 0.53
Nodes (6): Bink wavelet texture codec, GR2 container and pointer fix-ups, GR2 decoding pipeline, Oodle0 section decompressor, Shared range coder, Type-tree interpreter Gr2File

### Community 503 - "effects consumable_effects"
Cohesion: 0.60
Nodes (4): consumable_use_effect(), is_mercenary_potion(), maps_representative_consumables_to_their_use_effect(), mercenary_potions_are_flagged_and_still_have_a_use_effect()

### Community 506 - "game banner"
Cohesion: 0.40
Nodes (4): BannerKind, None, Once, Repeat

### Community 507 - "game event"
Cohesion: 0.40
Nodes (4): MvpFeedbackKind, Exp, Item, ItemDropped

### Community 511 - "effects cloud_projectile"
Cohesion: 0.40
Nodes (5): FlightMode, HitStop, Homing, Overshoot, StraightFade

### Community 512 - "effects stin"
Cohesion: 0.40
Nodes (5): SpawnKind, CurlPair, Fan, Single, Staggered

### Community 514 - "game graffiti"
Cohesion: 0.60
Nodes (4): a_quarter_turn_rotates_the_footprint_about_the_centre(), decal_quad(), GRAFFITI_CELLS, unrotated_decal_spans_the_cell_block_around_its_centre()

### Community 515 - "game minimap_mark"
Cohesion: 0.40
Nodes (4): MarkAction, Remove, Show, ShowTimed

### Community 516 - "src effect_viewer"
Cohesion: 0.60
Nodes (4): DEFAULT_GRF_PATH, main(), parse_args(), ParsedArgs

### Community 517 - "src rsw_viewer"
Cohesion: 0.50
Nodes (3): DEFAULT_GRF_PATH, main(), parse_args()

### Community 520 - "game chat_command"
Cohesion: 0.50
Nodes (4): RankKind, Alchemist, Blacksmith, Taekwon

### Community 521 - "game bgm_table"
Cohesion: 0.83
Nodes (3): lookup_is_case_insensitive_on_key(), parse_mp3_name_table(), parses_real_lines()

### Community 522 - "network connection"
Cohesion: 0.67
Nodes (3): ConnectionError, Disconnected, Io

### Community 523 - "src effect_viewer"
Cohesion: 0.50
Nodes (4): ShaderTarget, EffectFrustum, EffectGroundDisc, Sprite

### Community 528 - "effects magic_bolt"
Cohesion: 0.67
Nodes (3): BoltParams, FIRE_ARROW, ICE_ARROW

### Community 529 - "effects warp_zone"
Cohesion: 0.67
Nodes (3): PARAMS_BURST, PARAMS_SUSTAINED, WarpZoneParams

## Knowledge Gaps
- **1333 isolated node(s):** `MapChange`, `Logout`, `Death`, `Resurrect`, `App` (+1328 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 7596 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **60 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `EffectUpdateCtx` connect `effects spearbmr` to `effects casting visuals`, `effects skill visuals`, `renderer effect draw queue`, `tools effect viewer`, `renderer effect holder`, `effects skill mapping`, `effects render context`, `client app and scenes`, `effects effect_trait`, `src rsw_viewer`, `effects overthrust`, `effects cast_circle`, `effects throw_item`, `effects big_portal`, `effects hit_line`, `effects energy_drain`, `effects ready_portal`, `effects attack_energy`, `effects portal2`, `src app`, `effects chemical`, `effects gumgang`, `effects blitzbeat`, `renderer effect_sprite`, `effects fullscreen_overlay`, `effects status_up`, `effects pierce`, `effects potion_berserk`, `effects blessing`, `effects bottom_song`, `effects foot`, `effects endure`, `effects aciddemon`, `effects pressure`, `effects dome_ring`, `effects stormgust`, `effects magnum_break`, `effects cloud_projectile`, `effects healsp`, `effects hit`, `effects mapzone`, `effects pokjuk`, `effects warp_zone`, `effects wink`, `effects cloud`, `effects bash3d`, `effects bottom_magnus`, `effects potion_pillar`, `effects sma`, `effects soul_strike`, `effects waterfall`, `effects enhance`, `effects twilight`, `effects sonicblowhit`, `effects exit`, `effects rg_coin`, `effects teihit`, `effects bowling_bash`, `effects entry`, `effects frost_diver`, `effects revive`, `effects spraypond`, `effects body_buff`, `effects animated_texture_billboard`, `effects body_tint`, `effects bottom_volcano`, `effects electric`, `effects hit2`, `effects cartrevolution`, `effects magic_bolt`, `effects orbit_burst`, `effects grandcross`, `effects hitdark`, `effects napalmbeat`, `effects volcano`, `effects cone`, `effects fireball`, `effects sparkle_column`, `effects stin`, `effects body_tint`, `effects bottom_vertical`, `effects spherewind`, `effects defender`, `effects peong`, `effects tripleattack`, `effects yufitel_hit`, `effects multibody`, `effects chookgi`, `effects ghost`, `effects gravitation`, `effects light_sphere`, `effects super_angel`, `effects warp`, `effects flowercast`, `effects soul_breaker`, `effects bubble_drop`, `effects casting_ring`, `effects gumgang2`, `effects sightrasher`, `effects begin_asura`, `effects earthspike`, `effects grimtooth`, `effects mappillar`, `effects sakura`, `effects sight`, `effects yupitel`, `effects cartter`, `effects colorpaper`, `effects grimtooth_atk`, `effects guard`, `effects kouenka`, `effects sandwind`, `effects storm_kick`, `effects turnundead`, `effects heal`, `effects heavensdrive`, `effects providence`, `effects soullink`, `effects waterball2`, `effects linelink`, `effects hit5_6`, `effects wind`, `effects agiup`, `effects bottom_hermode`, `effects forest_light`, `effects teleportation`, `effects firesplashhit`, `effects black_devil`, `effects damage_number_effect`, `effects bottom_box`, `effects glasswall2`, `effects lockon`, `effects thunderstorm2`, `effects barrier`, `effects coldhit`, `effects firstaid`, `effects floor_aura`, `effects glasswall`, `effects icewall`, `effects callzone`, `effects dragonsmoke`, `effects saintwing`, `effects squarebody`, `effects bottom_light`, `effects bottom_out`, `effects portal_wind`, `effects tarot_card`, `effects texture_falling`, `effects bottom_landprotector`, `effects peong_up`, `effects waterball`, `effects jumpbody`, `effects cloud_projectile`, `effects fireivy`, `effects quakebody`, `effects ground_sample`, `effects slash`, `effects particle_up`, `effects particle_up`, `effects spinedbody`, `effects temp_result`, `effects heal`, `effects venomdust2`, `effects slash`, `effects portal_wind`, `effects warp_zone`, `effects coldhit`, `effects venomdust2`, `effects portal_wind`, `effects magic_bolt`, `effects storm_kick`, `effects begin_asura`?**
  _High betweenness centrality (0.145) - this node is a cross-community bridge._
- **Are the 7 inferred relationships involving `GameEvent` (e.g. with `ChatRoomMember` and `MouseSnapPrefs`) actually correct?**
  _`GameEvent` has 7 INFERRED edges - model-reasoned connections that need verification._
- **What connects `MapChange`, `Logout`, `Death` to the rest of the system?**
  _1333 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `game GameEvent definitions` be split into smaller, more focused modules?**
  _Cohesion score 0.0045871559633027525 - nodes in this community are weakly interconnected._
- **Why does `GameEvent` connect `game GameEvent definitions` to `ui-core frame and widget ids`, `ui-component window traits`, `ui-component-hot window registry`, `ui-component draw helpers`, `game minimap_mark`, `ui-component inventory and storage`, `ui-component chat window and tests`, `network packet handler`, `ui-component menu buttons`, `network packet sender`, `game inventory and items`, `game party and party HUD`, `ui-component chat room and dropdown`, `ui-component homunculus and mercenary`, `client app and scenes`, `ui-component basic_info_window`, `ui-component char_create_window`, `ui-component quest_window`, `ui-component minimap_window`, `ui-component levelup_notification_window`, `ui-component char_select_window`, `ui-component npc_shop`, `client game_state`, `ui-component vending_shop_window`, `ui-component mailbox_window`, `ui-component guild_window`, `ui-component char_select_window`, `ui-component npc_dialog`, `game targeting`, `ui-component character_info_window`, `ui-component make_item_window`, `ui-component item_list_selection_window`, `ui-component world_map_window`, `ui-component hotkey_bar`, `ui-component trade_window`, `ui-component card_insert_dialog`, `client login`, `ui-component skill_tree_window`, `game guild`, `ui-component login_server_list_window`, `ui-component server_list_window`, `ui-component item_info_window`, `ui-component chat_room_member_window`, `ui-component hotkey_config_window`, `ui-component quest_tracker`, `game quest`, `client party`, `ui-component context_menu`, `ui-component hud_menu`, `client companion`, `ui-component status_icon_bar`, `client marriage`, `ui-component graphic_options`, `ui-component storage_password_window`, `game mail`, `client production`, `game keybinding`, `game pet`, `game event`, `game show_digit`, `ui-component hotkey_bar`, `ui-component char_create_window`, `game monster_info`, `ui-component equipment_window`, `ui-component hotkey_bar`, `ui-component vending_setup_window`, `ui-component login_window`, `ui-component warp_list_window`, `game gm`, `ui-component character_info_window`, `ui-component character_info_window`, `ui-component shortcut_list_window`, `game event`, `ui-component char_create_window`, `game boss_info`, `client friends`, `game event`, `game banner`, `game event`?**
  _High betweenness centrality (0.101) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `WidgetId` (e.g. with `.build()` and `.new()`) actually correct?**
  _`WidgetId` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `ui-core frame and widget ids` be split into smaller, more focused modules?**
  _Cohesion score 0.008739162516140934 - nodes in this community are weakly interconnected._