#include "hash_chaining.h"
#include <iostream>
#include <string>

int main() {
    HashTableChaining ht(7);

    std::string keys[] = {"523456795", "123456789", "987654321", "100200300", "555666777", "111222333", "444888222"};
    std::string vals[] = {"val_1", "val_2", "val_3", "val_4", "val_5", "val_6", "val_7"};
    int count = (int)(sizeof(keys) / sizeof(keys[0]));

    for (int i = 0; i < count; ++i) {
        ht.insert(keys[i], vals[i]);
    }

    ht.debugPrint();

    std::string target = "523456795";
    std::string res = ht.find(target);
    std::cout << "Поиск : " << target << (!res.empty() ? (" -> " + res) : " не найден") << "\n";

    ht.remove(target);
    res = ht.find(target);
    std::cout << "Поиск : " << target << " после удаления: " << (!res.empty() ? res : "не найден") << "\n";

    ht.debugPrint();

    return 0;
}