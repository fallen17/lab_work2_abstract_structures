#include "hash_kukusha.h"
#include <iostream>

int main(){
    KukuStash ht(7, 10);

    int keys[] = {523456795, 123456789, 987654321, 100200300, 555666777, 111222333, 444888222};
    int count = (int)(sizeof(keys) / sizeof(keys[0]));

    for(int i = 0; i < count; ++i){
        ht.insert(keys[i]);
    }
    
    ht.debugPrint();
    int target = 523456795;
    std::cout << "Поиск : " << target << (ht.contains(target) ? " найден" : "нет") << "\n";
    ht.remove(target);
    std::cout << "Поиск : " << target << " после удаления: " << (ht.contains(target) ? "найден" : "нет") << "\n";

    return 0;
}