use rand::{rng, seq::SliceRandom};

#[derive(Debug)]
struct Card {
    suit: String,
    value: String,
    card: String,
}

#[derive(Debug)]
struct Deck {
    cards: Vec<Card>,
}

impl Deck {
    // Inherent implementation - associated function `new()`
    // Which is associated with contructor of `Deck` struct
    // Associated functions are not tied to specific instance
    fn new() -> Self {
        let suits = ["Hearts", "Spades", "Diamonds", "Clubs"];
        let values = ["Ace", "Two", "Three"];

        let mut cards = Vec::new();

        for suit in suits {
            for value in values {
                let card_in_deck = Card {
                    suit: String::from(suit),
                    value: String::from(value),
                    card: format!("{} of {}", value, suit),
                };
                cards.push(card_in_deck);
            }
        }

        Deck { cards }
    }

    fn shuffle(&mut self) {
        let mut range = rng();
        self.cards.shuffle(&mut range);
    }

    fn deal(&mut self, num_cards: usize) -> Vec<Card> {
        self.cards.split_off(self.cards.len() - num_cards)
    }
}

fn main() {
    // Even of nested data is being mutated/manipulated
    // mut is required for binding `deck`
    // method `shuffle()` will changed the order of cards
    let mut deck = Deck::new();
    deck.shuffle();
    println!("Here is your deck: {:#?}", deck);

    let dealt_cards = deck.deal(5);
    println!("Dealt cards are: {:#?}", dealt_cards)
}
