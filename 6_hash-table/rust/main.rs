mod hash_kukusha;

use hash_kukusha::KukuStash;

fn main() {
    let mut ht = KukuStash::new(7, 10);

    let keys = [
        523456795, 123456789, 987654321, 100200300, 555666777, 111222333, 444888222,
    ];

    for &k in &keys {
        ht.insert(k);
    }

    ht.debug_print();
    let target = 523456795;
    println!(
        "Поиск : {}{}",
        target,
        if ht.contains(target) {
            " найден"
        } else {
            "нет"
        }
    );
    ht.remove(target);
    println!(
        "Поиск : {} после удаления: {}",
        target,
        if ht.contains(target) {
            "найден"
        } else {
            "нет"
        }
    );
}