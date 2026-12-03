mod hash_kukusha;

use hash_kukusha::KukuStash;

fn main() {
    let mut ht = KukuStash::new(7, 10);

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

    for (k, v) in keys.iter().zip(vals.iter()) {
        ht.insert(k, v);
    }

    ht.debug_print();

    let target = "523456795";
    match ht.find(target) {
        Some(val) => println!("Поиск : {} -> {}", target, val),
        None => println!("Поиск : {} не найден", target),
    }

    ht.remove(target);

    match ht.find(target) {
        Some(val) => println!("Поиск : {} после удаления: {}", target, val),
        None => println!("Поиск : {} после удаления: не найден", target),
    }
}