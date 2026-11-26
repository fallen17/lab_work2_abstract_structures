#include "pyramide.h"
#include <sstream>

void parseBlock(const std::string& str, int64_t& w, int64_t& h) {
    std::stringstream ss(str);
    ss >> w >> h;
}

void quickSort(Array& arr, int left, int right) {
    if (left >= right) return;

    int i = left;
    int j = right;
    
    int64_t pivot_w, pivot_h;
    parseBlock(arr.get((left + right) / 2), pivot_w, pivot_h);

    while (i <= j) {
        int64_t w_i, h_i;
        parseBlock(arr.get(i), w_i, h_i);
        while (w_i < pivot_w) {
            i++;
            parseBlock(arr.get(i), w_i, h_i);
        }

        int64_t w_j, h_j;
        parseBlock(arr.get(j), w_j, h_j);
        while (w_j > pivot_w) {
            j--;
            parseBlock(arr.get(j), w_j, h_j);
        }

        if (i <= j) {
            std::string temp = arr.get(i);
            arr.replace(i, arr.get(j));
            arr.replace(j, temp);
            i++;
            j--;
        }
    }

    if (left < j) quickSort(arr, left, j);
    if (i < right) quickSort(arr, i, right);
}

int64_t calcMaxPyrH(Array& blocks) {
    if (blocks.length() == 0) {
        return 0;
    }

    if (blocks.length() > 1) {
        quickSort(blocks, 0, (int)(blocks.length()) - 1);
    }

    int64_t total_height = 0;
    int64_t current_w = -1;
    int64_t max_h_for_w = 0;

    for (size_t i = 0; i < blocks.length(); ++i) {
        int64_t w, h;
        parseBlock(blocks.get(i), w, h);

        if (w == current_w) {
            if (h > max_h_for_w) {
                max_h_for_w = h;
            }
        } else {
            total_height += max_h_for_w;
            current_w = w;
            max_h_for_w = h;
        }
    }
    total_height += max_h_for_w;

    return total_height;
}