#include <string>
#include <vector>

class Solution {
public:
    std::string longestCommonPrefix(std::vector<std::string>& strs) {
        std::string res = "";
        std::string min_str = strs[0];
        for (auto str : strs) if (str.size() < min_str.size()) min_str = str;

        for (int i = 0; i < min_str.size(); i++)
        {
            bool match = true;
            for (int j = 0; j < strs.size(); j++)
            {
                if (strs[j][i] != min_str[i]) match = false;
            }

            if (match) res += min_str[i];
            else break;
        }

        return res;
    }
};