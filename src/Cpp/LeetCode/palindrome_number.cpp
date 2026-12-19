#include <string>
#include <algorithm>

class Solution {
public:
    bool isPalindrome(int x) {
        std::string s = std::to_string(x);
        std::reverse(s.begin(), s.end());
        if (std::to_string(x) == s) return true;
        return false;
    }
};