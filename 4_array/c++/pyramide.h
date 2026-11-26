#ifndef PYRAMID_H
#define PYRAMID_H

#include <string>
#include <cstdint>
#include "array.h"

void parseBlock(const std::string& str, int64_t& w, int64_t& h);
void quickSort(Array& arr, int left, int right);
int64_t calcMaxPyrH(Array& blocks);

#endif