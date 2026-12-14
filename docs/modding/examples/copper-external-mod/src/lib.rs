//! Example external Horizon / Nokor mod compiled to `mod.wasm`.
//!
//! Build with:
//!   `cargo nokor-mod build --wasm`
//! Drop `target/nokor-mod/copper_external_mod.hmod` (or this unpacked folder after build) into `<game_dir>/mods/`.

use mod_api::{
    Block, BlockPart, BlockProperties, BlockState, BlocksEvent, BreakBlockEvent, Command,
    CommandArgumentValue, Flow, Hooks, HostSide, InteractionResult, Item, ItemPart, ItemsEvent,
    LevelRandomHost, LivingDamagePreEvent, PlayerLoggedInEvent, Rarity, RegisterCommandsEvent,
    Registrar, RegistrationContext, RunModCommandEvent, ServerHost, ServerTickEvent,
    ServerTickPhase, Text, UseItemEvent, UseWithoutItemEvent,
};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static SERVER_TICKS: AtomicU64 = AtomicU64::new(0);
static COPPER_SHIELD_ACTIVE: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
pub struct CopperExternalMod;

/// Custom behaviour attached to `copper_external_mod:copper_lamp`.
struct CopperLampPart;

#[mod_api::nokor_part]
impl BlockPart for CopperLampPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        _event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        host.messages().broadcast(Text::literal(
            "[CopperMod] You interacted with a Copper Lamp!",
        ));
        Some(InteractionResult::Success)
    }
}

/// Custom behaviour attached to `copper_external_mod:copper_wand`.
struct CopperWandPart;

#[mod_api::nokor_part]
impl ItemPart for CopperWandPart {
    fn use_item(
        &self,
        host: HostSide<'_>,
        _event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if let HostSide::Server(server) = host {
            let shielded = !COPPER_SHIELD_ACTIVE.load(Ordering::Relaxed);
            COPPER_SHIELD_ACTIVE.store(shielded, Ordering::Relaxed);
            server.messages().broadcast(Text::literal(format!(
                "[CopperMod] Copper Shield toggled: {}",
                if shielded { "ON (-50% incoming damage)" } else { "OFF" }
            )));
        }
        None
    }
}

#[mod_api::nokor_mod]
impl Hooks for CopperExternalMod {
    /// 1a. Register custom Block declarations with custom hardness, light emission, and textures.
    fn blocks(&self, _cx: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        let mut lamp = Block::new("copper_external_mod:copper_lamp", "minecraft:amethyst_block");
        lamp.properties = BlockProperties {
            hardness: Some(2.5),
            light: Some(15),
            requires_tool: Some(true),
            ..BlockProperties::default()
        };
        event.blocks.push(lamp);
    }

    /// 1b. Register custom Item declarations with rarity and stack size.
    fn items(&self, _cx: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        let mut wand = Item::new("copper_external_mod:copper_wand", "minecraft:blaze_rod");
        wand.max_stack_size = Some(1);
        wand.rarity = Some(Rarity::Rare);
        event.items.push(wand);
    }

    /// 1c. Attach interactive `BlockPart` & `ItemPart` logic to our custom keys.
    fn register(&self, registrar: &mut dyn Registrar, _cx: &RegistrationContext) {
        let lamp_key = registrar.block_key("copper_external_mod:copper_lamp");
        registrar.block_part(lamp_key, CopperLampPart);

        let wand_key = registrar.item_key("copper_external_mod:copper_wand");
        registrar.item_part(wand_key, CopperWandPart);
    }

    /// 2a. Player Join Event: greet joining players.
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if let Some(player) = host.player(event.player) {
            let _ = player.tell(
                host,
                Text::literal(format!(
                    "Welcome {}, Copper External Mod is active! Try /copper status",
                    event.name
                )),
            );
        }
    }

    /// 2b. Block Break Event: boost XP when mining our custom block or protect bedrock-adjacent ores.
    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        let state: BlockState = event.state;
        if host.block_state_id("copper_external_mod:copper_lamp") == Some(state) {
            *event.exp_to_drop = Some(10);
        }
        Flow::Continue
    }

    /// 2c. Entity Damage Event: listen and reduce player damage by 50% when Copper Shield is ON.
    fn living_damage_pre(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePreEvent<'_>,
    ) {
        if COPPER_SHIELD_ACTIVE.load(Ordering::Relaxed) && event.kind == "minecraft:player" {
            let current = event.container.new_damage();
            event.container.set_new_damage((current * 0.5).max(0.0));
        }
    }

    /// 2d. Server Tick Event: track server ticks cleanly.
    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        let ticks = SERVER_TICKS.fetch_add(1, Ordering::Relaxed) + 1;
        if ticks % 1200 == 0 {
            host.messages().broadcast(Text::literal(format!(
                "[CopperMod] Heartbeat: {ticks} ticks elapsed"
            )));
        }
    }

    /// 3a. Register custom chat commands (`/copper status`, `/copper shield <enabled:boolean>`).
    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        event.commands.extend([
            Command::new("copper status"),
            Command::new("copper shield <enabled:boolean>"),
        ]);
    }

    /// 3b. Handle custom chat commands when executed by a player or console.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if event.command.literals.first().map(String::as_str) != Some("copper") {
            return Flow::Continue;
        }
        match event.command.literals.get(1).map(String::as_str) {
            Some("status") => {
                let ticks = SERVER_TICKS.load(Ordering::Relaxed);
                let shield = COPPER_SHIELD_ACTIVE.load(Ordering::Relaxed);
                host.commands().feedback(
                    &event.source,
                    Text::literal(format!(
                        "[CopperMod] ticks={ticks}, copper_shield={shield}"
                    )),
                );
                Flow::Cancel
            }
            Some("shield") => {
                if let Some(CommandArgumentValue::Boolean(enabled)) =
                    event.command.arguments.first().map(|arg| &arg.value)
                {
                    COPPER_SHIELD_ACTIVE.store(*enabled, Ordering::Relaxed);
                    host.commands().feedback(
                        &event.source,
                        Text::literal(format!("[CopperMod] Copper Shield set to {enabled}")),
                    );
                }
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }
}
