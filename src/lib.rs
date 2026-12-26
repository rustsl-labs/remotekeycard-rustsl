//! Keycards work from the inventory, without holding them.
//!
//! A port of [RemoteKeycard](https://github.com/Unbistrackted/RemoteKeycard) 3.5.0 by Beryl and
//! Parkeymon, maintained by Unbistrackted.
use sl_plugin::prelude::*;

#[cfg(test)]
mod tests;

/// `config.toml`, with the keys of the original.
#[derive(Serialize, Deserialize)]
pub struct Config {
    is_enabled: bool,
    /// Logs every time somebody has no access with what they hold.
    debug: bool,
    /// Whether amnesia keeps the cards in the inventory from working.
    amnesia_matters: bool,
    affect_generators: bool,
    affect_warhead_panel: bool,
    affect_scp_lockers: bool,
    affect_doors: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            is_enabled: true,
            debug: false,
            amnesia_matters: true,
            affect_generators: true,
            affect_warhead_panel: true,
            affect_scp_lockers: true,
            affect_doors: true,
        }
    }
}

/// What something asks of a card.
#[derive(Clone, Copy)]
struct Access {
    needs: DoorPermissions,
    /// Whether a card needs all of `needs`, not just one.
    all: bool,
    /// Whether a surface access pass works too. The game only takes it to open doors.
    pass: bool,
}
impl Access {
    fn allows(self, card: DoorPermissions) -> bool {
        // What asks for nothing is shut for another reason, and no card changes that.
        self.needs != DoorPermissions::NONE
            && if self.all { card.has(self.needs) } else { card.0 & self.needs.0 != 0 }
    }
}

pub struct RemoteKeycard {
    config: Config,
}

impl Plugin for RemoteKeycard {
    type Config = Config;

    fn enable(config: Config, hooks: &mut Hooks<Self>) -> Result<Self> {
        if !config.is_enabled {
            info!("is_enabled is false in the config, so this does nothing");
            return Ok(Self { config });
        }
        if config.affect_doors {
            hooks.on(Self::door);
        }
        if config.affect_generators {
            hooks.on(Self::generator);
        }
        if config.affect_scp_lockers {
            hooks.on(Self::locker);
        }
        if config.affect_warhead_panel {
            hooks.on(Self::warhead);
        }
        Ok(Self { config })
    }
}

impl RemoteKeycard {
    fn door(&mut self, e: &mut PlayerInteractingDoor) {
        if e.allowed && !e.can_open && !e.door.is_locked() {
            let (needs, all) = (e.door.permissions(), e.door.needs_all_permissions());
            e.can_open = self.use_card(e.player, Access { needs, all, pass: !e.door.is_open() }, "a door");
        }
    }

    fn generator(&mut self, e: &mut PlayerUnlockingGenerator) {
        if e.allowed && !e.can_open {
            // The same for every generator of the game.
            let access = Access { needs: DoorPermissions::ARMORY_2, all: false, pass: false };
            e.can_open = self.use_card(e.player, access, "a generator");
        }
    }

    fn locker(&mut self, e: &mut PlayerInteractingLocker) {
        if e.allowed && !e.can_open {
            let access = Access { needs: e.locker.permissions(e.chamber), all: true, pass: false };
            e.can_open = self.use_card(e.player, access, "a locker");
        }
    }

    fn warhead(&mut self, e: &mut PlayerUnlockingWarhead) {
        if e.allowed && !e.can_open {
            let access = Access { needs: DoorPermissions::ALPHA_WARHEAD, all: false, pass: false };
            e.can_open = self.use_card(e.player, access, "the warhead panel");
        }
    }

    /// Whether the player has a card for this. A surface access pass is used up.
    fn use_card(&self, player: Player, access: Access, what: &str) -> bool {
        let card = self.find_card(player, access);
        if self.config.debug {
            let found = card.map_or("no card".into(), |c| format!("{:?}", c.kind()));
            info!("{} at {what} that asks for {:?}: {found}", player.name(), access.needs);
        }
        if let Some(pass) = card.filter(|c| c.kind() == ItemType::SurfaceAccessPass) {
            pass.remove();
        }
        card.is_some()
    }

    fn find_card(&self, player: Player, access: Access) -> Option<Item> {
        if self.config.amnesia_matters && player.effect(Effect::AmnesiaVision) > 0 {
            return None;
        }
        let items = player.items();
        // Cards that stay come first, so that no pass is wasted.
        let card = items.iter().find(|i| access.allows(i.keycard_permissions()));
        // The game has already looked at what the player holds. If that is a pass, it was used
        // a moment ago and is about to vanish.
        let pass = || {
            let usable = access.pass && access.allows(DoorPermissions::EXIT_GATES);
            items.iter().find(|i| usable && i.kind() == ItemType::SurfaceAccessPass && !i.is_held())
        };
        card.or_else(pass).copied()
    }
}

sl_plugin::export_plugin!(RemoteKeycard, "RemoteKeycard");
