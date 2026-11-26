#include <iostream>
#include <string>
#include <cstdint>
#include "array.h"
#include "pyramide.h"

int main() {
    std::ios_base::sync_with_stdio(false);
    std::cin.tie(NULL);

    size_t n;
    if (!(std::cin >> n)) return 0;

    Array blocks;
    blocks.init(n);

    for (size_t i = 0; i < n; ++i) {
        int64_t w, h;
        std::cin >> w >> h;
        blocks.push_back(std::to_string(w) + " " + std::to_string(h));
    }

    std::cout << calcMaxPyrH(blocks) << "\n";

    delete[] blocks.data;

    return 0;
}