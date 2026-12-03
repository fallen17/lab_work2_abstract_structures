mod hash_chaining;

use hash_chaining::HashTableChaining;

fn main() {
    let mut ht = HashTableChaining::new(7);

    let keys = [
        "523456795",
        "123456789",
        "987654321",
        "100200300",
        "555666777",
        "111222333",
        "444888222",
    ];
    let vals = [
        "val_1", "val_2", "val_3", "val_4", "val_5", "val_6", "val_7",
    ];

    for i in 0..keys.len() {
        ht.insert(keys[i], vals[i]);
    }

    ht.debug_print();

    let target = "523456795";
    match ht.find(target) {
        Some(res) => println!("Поиск : {} -> {}", target, res),
        None => println!("Поиск : {} не найден", target),
    }

    ht.remove(target);
    match ht.find(target) {
        Some(res) => println!("Поиск : {} после удаления: {}", target, res),
        None => println!("Поиск : {} после удаления: не найден", target),
    }
}