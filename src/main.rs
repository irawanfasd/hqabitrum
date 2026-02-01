#[derive(Debug)]
enum ItemType {
    Weapon,
    Armor,
    Potion,
}

#[derive(Debug)]
struct Item {
    name: String,
    item_type: ItemType,
    value: u32,
}

struct Inventory {
    items: Vec<Item>,
    max_slots: usize,
}

impl Inventory {
    fn new(max_slots: usize) -> Self {
        Inventory {
            items: Vec::new(),
            max_slots,
        }
    }

    fn is_full(&self) -> bool {
        self.items.len() >= self.max_slots
    }

    fn add_item(&mut self, item: Item) -> Result<(), String> {
        if self.is_full() {
            Err(String::from("Inventory is full"))
        } else {
            self.items.push(item);
            Ok(())
        }
    }

    fn remove_item(&mut self, index: usize) -> Result<Item, String> {
        if index < self.items.len() {
            Ok(self.items.remove(index))
        } else {
            Err(String::from("Invalid item index"))
        }
    }

    fn get_item(&self, index: usize) -> Option<&Item> {
        self.items.get(index)
    }

    fn total_value(&self) -> u32 {
        self.items.iter().map(|item| item.value).sum()
    }

    fn print_items(&self) {
        for (i, item) in self.items.iter().enumerate() {
            println!(
                "{}: {:?} - {} (Value: {})",
                i, item.item_type, item.name, item.value
            );
        }
    }
}

fn main() {
    let mut inventory = Inventory::new(5);

    let items = vec![
        Item {
            name: String::from("Sword"),
            item_type: ItemType::Weapon,
            value: 150,
        },
        Item {
            name: String::from("Shield"),
            item_type: ItemType::Armor,
            value: 100,
        },
        Item {
            name: String::from("Helmet"),
            item_type: ItemType::Armor,
            value: 80,
        },
        Item {
            name: String::from("Health Potion"),
            item_type: ItemType::Potion,
            value: 50,
        },
        Item {
            name: String::from("Mana Potion"),
            item_type: ItemType::Potion,
            value: 60,
        },
    ];

    // Tambahkan 5 item
    for item in items {
        inventory.add_item(item).unwrap();
    }

    // Coba tambah item saat inventory penuh
    let extra_item = Item {
        name: String::from("Axe"),
        item_type: ItemType::Weapon,
        value: 120,
    };

    match inventory.add_item(extra_item) {
        Ok(_) => println!("Item added successfully"),
        Err(e) => println!("Error: {}", e),
    }

    // Remove item tertentu
    match inventory.remove_item(2) {
        Ok(removed_item) => println!("Removed item: {:?}", removed_item),
        Err(e) => println!("Error: {}", e),
    }

    // Hitung total value
    println!("Total inventory value: {}", inventory.total_value());

    // Print semua item
    println!("\nCurrent Inventory:");
    inventory.print_items();
}
