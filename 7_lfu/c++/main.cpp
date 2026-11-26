#include <iostream>
#include <string>
#include "lfuCache.h"

int main() {
    int cap, q;
    if (!(std::cin >> cap >> q)) return 0;

    LFUCache cache(cap);

    for (int i = 0; i < q; ++i) {
        std::string query;
        std::cin >> query;
        if (query == "SET") {
            int x, y;
            std::cin >> x >> y;
            cache.set(x, y);
        } else if (query == "GET") {
            int x;
            std::cin >> x;
            std::cout << cache.get(x) << " ";
        }
    }
    std::cout << std::endl;

    return 0;
}