#include "day2.h"

#include <algorithm>
#include <iostream>
#include <map>

const std::string chars = "_oygbvr";
std::map<char, int> positions;

int solve(const std::string& input) {
    int pos = 0, travelled = 0;

    //                                             lol
    for (auto c = input.begin(); c != input.end(); c++) {
        int next = positions.at(*c);
        int dist = (next - pos) % 6;
        // The % operator in C++ doesn't handle negative mod correctly.
        if (dist <= 0)
            dist += 6;
        travelled += dist;
        pos = next;
    }

    return travelled;
}

void day2(std::string input) {
    for (int i = 0; i < chars.length(); i++)
        positions[chars[i]] = i;

    std::cout << "Part 1: " << solve(input) << std::endl;

    std::sort(input.begin(), input.end(), [&](char a, char b) {
        return positions[a] > positions[b];
    });
    std::cout << "Part 2: " << solve(input) << std::endl;
}
