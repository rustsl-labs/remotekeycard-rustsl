//! The handlers, with a server that only knows one player.
use super::*;
use sl_plugin::abi::id;
use sl_plugin::host::{lend, Caller};
use std::collections::HashMap;

const PLAYER: Player = Player(5);
const DOOR: Door = Door(3);

#[derive(Default)]
struct Server {
    answers: HashMap<(u32, Vec<u8>), Vec<u8>>,
    removed: Vec<u32>,
}
impl Server {
    fn answer(&mut self, call: &str, args: impl Serialize, value: impl Serialize) {
        let key = (id(call), postcard::to_stdvec(&args).unwrap());
        self.answers.insert(key, postcard::to_stdvec(&value).unwrap());
    }
    /// Puts these cards in the inventory, the first one with the number 1.
    fn carrying(cards: &[(ItemType, DoorPermissions)]) -> Self {
        let mut server = Self::default();
        let items: Vec<Item> = (1..=cards.len() as u32).map(Item).collect();
        for (item, (kind, permissions)) in items.iter().zip(cards) {
            server.answer("Item.kind()ItemType", (item.0, ()), kind);
            server.answer("Item.keycard_permissions()DoorPermissions", (item.0, ()), permissions);
        }
        server.answer("Player.items()Vec<Item>", (PLAYER.0, ()), items);
        server
    }
    fn door(mut self, needs: DoorPermissions, all: bool) -> Self {
        self.answer("Door.permissions()DoorPermissions", (DOOR.0, ()), needs);
        self.answer("Door.needs_all_permissions()bool", (DOOR.0, ()), all);
        self
    }
    fn opens(&mut self, config: Config) -> bool {
        let mut e = PlayerInteractingDoor { player: PLAYER, door: DOOR, can_open: false, allowed: true };
        lend(self, || RemoteKeycard { config }.door(&mut e));
        e.can_open
    }
}
impl Caller for Server {
    fn call(&mut self, call: u32, args: &[u8], out: &mut Vec<u8>) -> bool {
        if call == id("Item.remove()") {
            self.removed.push(postcard::from_bytes::<(u32, ())>(args).unwrap().0);
        } else if let Some(answer) = self.answers.get(&(call, args.into())) {
            out.extend(answer);
        } else if sl_plugin::api::is_change(call) == Some(false) {
            // Zero, false or an empty list.
            out.push(0);
        }
        true
    }
}

const O5: (ItemType, DoorPermissions) = (ItemType::KeycardO5, DoorPermissions::ALL);
const PASS: (ItemType, DoorPermissions) = (ItemType::SurfaceAccessPass, DoorPermissions::NONE);
const COIN: (ItemType, DoorPermissions) = (ItemType::Coin, DoorPermissions::NONE);
fn guard() -> (ItemType, DoorPermissions) {
    (ItemType::KeycardGuard, DoorPermissions::CONTAINMENT_1 | DoorPermissions::ARMORY_1)
}

#[test]
fn a_card_in_the_inventory_opens_what_it_would_open_in_the_hand() {
    let armory = |cards: &[_]| Server::carrying(cards).door(DoorPermissions::ARMORY_1, false).opens(Config::default());
    assert!(armory(&[COIN, guard()]));
    assert!(!armory(&[COIN]));
    assert!(!armory(&[]));
    let both = DoorPermissions::ARMORY_1 | DoorPermissions::ARMORY_2;
    let opens = |all| Server::carrying(&[guard()]).door(both, all).opens(Config::default());
    assert!(opens(false));
    assert!(!opens(true));
}

#[test]
fn locks_and_other_plugins_keep_their_say() {
    let server = || Server::carrying(&[O5]).door(DoorPermissions::ARMORY_1, false);
    let mut locked = server();
    locked.answer("Door.locks()DoorLock", (DOOR.0, ()), DoorLock::ADMIN);
    assert!(!locked.opens(Config::default()));
    // Without a permission to ask for, something else said no.
    assert!(!Server::carrying(&[O5]).door(DoorPermissions::NONE, false).opens(Config::default()));

    let mut e = PlayerInteractingDoor { player: PLAYER, door: DOOR, can_open: false, allowed: false };
    lend(&mut server(), || RemoteKeycard { config: Config::default() }.door(&mut e));
    assert!(!e.can_open && !e.allowed);
}

#[test]
fn amnesia_makes_people_forget_their_cards() {
    let mut server = Server::carrying(&[O5]).door(DoorPermissions::ARMORY_1, false);
    server.answer("Player.effect(Effect,)u8", (PLAYER.0, (Effect::AmnesiaVision,)), 1u8);
    assert!(!server.opens(Config::default()));
    assert!(server.opens(Config { amnesia_matters: false, ..Default::default() }));
}

#[test]
fn a_pass_opens_one_gate_and_is_gone() {
    let gate = |cards: &[_]| Server::carrying(cards).door(DoorPermissions::EXIT_GATES, false);
    let mut server = gate(&[COIN, PASS]);
    assert!(server.opens(Config::default()));
    assert_eq!(server.removed, [2]);

    // A card that stays goes first.
    let mut server = gate(&[PASS, O5]);
    assert!(server.opens(Config::default()));
    assert!(server.removed.is_empty());

    // It neither closes gates nor works twice, nor does it open anything else.
    let mut open = gate(&[PASS]);
    open.answer("Door.is_open()bool", (DOOR.0, ()), true);
    let mut used = gate(&[PASS]);
    used.answer("Item.is_held()bool", (1u32, ()), true);
    let armory = Server::carrying(&[PASS]).door(DoorPermissions::ARMORY_1, false);
    for mut server in [open, used, armory] {
        assert!(!server.opens(Config::default()));
        assert!(server.removed.is_empty());
    }
}

#[test]
fn generators_lockers_and_the_warhead_ask_for_their_own_permissions() {
    let with = |permissions| Server::carrying(&[(ItemType::KeycardCustomSite02, permissions)]);
    let generator = |permissions| {
        let mut e = PlayerUnlockingGenerator { player: PLAYER, generator: Generator(0), can_open: false, allowed: true };
        lend(&mut with(permissions), || RemoteKeycard { config: Config::default() }.generator(&mut e));
        e.can_open
    };
    assert!(generator(DoorPermissions::ARMORY_2) && !generator(DoorPermissions::ARMORY_1));

    let warhead = |permissions| {
        let mut e = PlayerUnlockingWarhead { player: PLAYER, can_open: false, allowed: true };
        lend(&mut with(permissions), || RemoteKeycard { config: Config::default() }.warhead(&mut e));
        e.can_open
    };
    assert!(warhead(DoorPermissions::ALPHA_WARHEAD) && !warhead(DoorPermissions::ARMORY_2));

    // Lockers want every permission. The Micro H.I.D. asks for none, and no card opens it.
    let locker = |needs: DoorPermissions, permissions| {
        let mut server = with(permissions);
        server.answer("Locker.permissions(u32,)DoorPermissions", (7u32, (2u32,)), needs);
        let mut e = PlayerInteractingLocker { player: PLAYER, locker: Locker(7), chamber: 2, can_open: false, allowed: true };
        lend(&mut server, || RemoteKeycard { config: Config::default() }.locker(&mut e));
        e.can_open
    };
    let pedestal = DoorPermissions::CHECKPOINTS | DoorPermissions::CONTAINMENT_2;
    assert!(locker(pedestal, DoorPermissions::ALL));
    assert!(!locker(pedestal, DoorPermissions::CONTAINMENT_2));
    assert!(!locker(DoorPermissions::NONE, DoorPermissions::ALL));
}
