use std::thread::Thread;

use crate::card::Card;
use crate::utils::read_input;
use rand::seq::SliceRandom;

#[derive(Debug, Clone)]
pub enum Item {
    MagicJuice(i32), //Healing
    Sword(i32), //Increase damage
    Shield(i32), //Increase defense
}

impl Item {
    pub fn apply(&self, card: &mut Card) {
        match self {
            Item::MagicJuice(heal) => {
                card.hp = (card.hp + heal).min(card.hp_max);
                println!("{} used healing item, received + {}Hp", card.name, heal);
            }

            Item::Sword(bonus) => {
                card.attack = card.attack + bonus;
                println!("{} got stronger, received + {} Attack", card.name, bonus);
            }

            Item::Shield(bonus) => {
                card.defense = card.defense + bonus;
                println!("{} increased protection, received + {} Defense", card.name, bonus);
            }
        }
    }
}

pub fn offer_reward(player: &mut Card, pool_item: &[Item]) {
    println!("----CHOSE A GIFT----");    
    let mut rng = rand::thread_rng();
    let options: Vec<&Item> = pool_item.choose_multiple(&mut rng, 3).collect();
    if options.is_empty(){
        println!("There are no items avaible.");
        return;
    }
    for (index, item) in options.iter().enumerate() {
        println!("[{}] {:?}", index + 1, item);
    }
    loop {
        let choice = read_input("Chose a item: ");
        if let Ok(num) = choice.parse::<usize>() {
            if num > 0 && num <= options.len() {
                let chosen = options[num - 1].clone();
                player.inventory.push(chosen);
                break;
            }
        }
        println!("Choose right!!!");
    }
}
