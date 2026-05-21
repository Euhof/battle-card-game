use crate::card::Card;
use crate::utils::read_input;

#[derive(Debug, Clone)]
pub enum Item {
    MagicJuice(u32), //Healing
    Sword(u32), //Increase damage
    Shield(u32), //Increase defense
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
