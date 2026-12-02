#include <functional>
#include <iostream>
#include <sstream>
#include <fstream>
#include <unordered_map>
#include "day2.h"

std::unordered_map<int, std::function<void(std::string)>> functions {
    {2, day2}
};

int main() {
    std::cout << "Enter the day you want to solve: ";
    std::cout.flush();

    int day;
    std::cin >> day;

    std::stringstream ss;
    ss << "../input/day" << day << ".txt";
    std::string dayFile;
    ss >> dayFile;

    std::ifstream ifs(dayFile);
    std::string input(std::istreambuf_iterator<char>{ifs}, {});
    if (input.back() == '\n') {
        input.pop_back();
    }

    functions.at(day)(input);
}
