use rand::Rng;
use rand::distributions::{IndependentSample, Weighted, WeightedChoice};
use tcod::colors::*;

use super::Map;
use super::rect::Rect;
use crate::ai::Ai;
use crate::items::{Equipment, Item, Slot};
use crate::object::{is_blocked, DeathCallback, Fighter, Object};

pub struct Transition {
    pub level: u32,
    pub value: u32,
}

pub fn from_dungeon_level(table: &[Transition], level: u32) -> u32 {
    table
        .iter()
        .rev()
        .find(|transition| level >= transition.level)
        .map_or(0, |transition| transition.value)
}

pub fn place_objects(room: Rect, map: &Map, objects: &mut Vec<Object>, level: u32) {
    let max_monsters = from_dungeon_level(
        &[
            Transition { level: 1, value: 2 },
            Transition { level: 4, value: 3 },
            Transition { level: 6, value: 5 },
        ],
        level,
    );
    let monster_chances = &mut [
        Weighted {
            weight: 80,
            item: "orc",
        },
        Weighted {
            weight: from_dungeon_level(
                        &[
                            Transition {
                                level: 3,
                                value: 15,
                            },
                            Transition {
                                level: 5,
                                value: 30,
                            },
                            Transition {
                                level: 7,
                                value: 60,
                            },
                        ],
                        level,
                    ),
            item: "troll",
        }
    ];
    let monster_choice = WeightedChoice::new(monster_chances);
    let num_monsters = rand::thread_rng().gen_range(0, max_monsters+1);

    for _ in 0..num_monsters {
        let x = rand::thread_rng().gen_range(room.x1 + 1, room.x2);
        let y = rand::thread_rng().gen_range(room.y1 + 1, room.y2);

        if is_blocked(x, y, map, objects) {
            continue;
        }

        let mut monster = match monster_choice.ind_sample(&mut rand::thread_rng()) {
            "orc" => {
                let mut orc = Object::new(x, y, 'o', "orc", DESATURATED_GREEN, true);
                orc.fighter = Some(Fighter {
                    max_hp: 20,
                    hp: 20,
                    base_defense: 0,
                    base_power: 4,
                    xp: 35,
                    on_death: DeathCallback::Monster,
                });
                orc.ai = Some(Ai::Basic);
                orc
            },
            "troll" => {
                let mut troll = Object::new(x, y, 'T', "troll", DARKER_GREEN, true);
                troll.fighter = Some(Fighter{
                    max_hp: 30,
                    hp: 30,
                    base_defense: 2,
                    base_power: 8,
                    xp: 100,
                    on_death: DeathCallback::Monster,
                });
                troll.ai = Some(Ai::Basic);
                troll
            },
            _ => unreachable!(),
        };

        monster.alive = true;
        objects.push(monster);
    }

    let max_items = from_dungeon_level(
        &[
            Transition { level: 1, value: 1 },
            Transition { level: 4, value: 2 },
        ],
        level,
    );
    let item_chances = &mut [
        Weighted {
            weight: 35,
            item: Item::Heal,
        },
        Weighted {
            weight: from_dungeon_level(
                        &[Transition {
                            level: 4,
                            value: 25,
                        }],
                        level,
                    ),
            item: Item::Lightning,
        },
        Weighted {
            weight: from_dungeon_level(
                        &[Transition {
                            level: 6,
                            value: 25,
                        }],
                        level,
                    ),
            item: Item::Fireball,
        },
        Weighted {
            weight: from_dungeon_level(
                        &[Transition {
                            level: 2,
                            value: 10,
                        }],
                        level,
                    ),
            item: Item::Confuse,
        },
        Weighted {
            weight: from_dungeon_level(&[Transition { level: 4, value: 5 }], level),
            item: Item::Sword
        },
        Weighted {
            weight: from_dungeon_level(&[
                        Transition {
                            level: 8,
                            value: 15,
                        }],
                        level,
                    ),
            item: Item::Shield,
        },
    ];
    let item_choice = WeightedChoice::new(item_chances);
    let num_items = rand::thread_rng().gen_range(0, max_items+1);

    for _ in 0..num_items {
        let x = rand::thread_rng().gen_range(room.x1 + 1, room.x2);
        let y = rand::thread_rng().gen_range(room.y1 + 1, room.y2);

        if !is_blocked(x, y, map, objects) {
            let mut item = match item_choice.ind_sample(&mut rand::thread_rng()) {
                Item::Sword => {
                    let mut object = Object::new(x, y, '/', "sword", SKY, false);
                    object.item = Some(Item::Sword);
                    object.equipment = Some(Equipment {
                        slot: Slot::RightHand,
                        equipped: false,
                        power_bonus: 4,
                        defense_bonus: 0,
                    });
                    object
                },
                Item::Shield => {
                    let mut object = Object::new(x, y, '[', "shield", DARKER_ORANGE, false);
                    object.item = Some(Item::Shield);
                    object.equipment = Some(Equipment {
                        slot: Slot::LeftHand,
                        equipped: false,
                        power_bonus: 0,
                        defense_bonus: 2,
                    });
                    object
                },
                Item::Heal => {
                    let mut object = Object::new(x, y, '!', "healing potion", LIGHTEST_MAGENTA, false);
                    object.item = Some(Item::Heal);
                    object
                },
                Item::Lightning => {
                    let mut object = Object::new(
                        x,
                        y,
                        '#',
                        "scroll of lighting bolt",
                        LIGHT_YELLOW,
                        false,
                    );
                    object.item = Some(Item::Lightning);
                    object
                },
                Item::Fireball => {
                    let mut object: Object = Object::new(
                        x,
                        y,
                        '#',
                        "scroll of fireball",
                        LIGHT_YELLOW,
                        false,
                    );
                    object.item = Some(Item::Fireball);
                    object
                },
                Item::Confuse => {
                    let mut object = Object::new(
                        x,
                        y,
                        '#',
                        "scroll of confusion",
                        LIGHT_YELLOW,
                        false
                    );
                    object.item = Some(Item::Confuse);
                    object
                },
            };
            item.always_visible = true;
            objects.push(item);
        }
    }
}
