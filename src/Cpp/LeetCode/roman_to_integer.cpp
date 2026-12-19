#include <string>
#include <vector>

class Solution
{
public:
    int romanToInt(std::string s)
    {
        int sum = 0;
        auto change = std::vector<int>();

        for (char c : s)
        {
            switch (c)
            {
            case 'I': change.push_back(1); break;
            case 'V': change.push_back(5); break;
            case 'X': change.push_back(10); break;
            case 'L': change.push_back(50); break;
            case 'C': change.push_back(100); break;
            case 'D': change.push_back(500); break;
            case 'M': change.push_back(1000); break;
            default: break;
            }
        }

        for (int i = 0; i < change.size(); i++)
        {
            int next = 0;
            try
            {
                next = change.at(i + 1);
            } catch (std::out_of_range e)
            {
                sum += change[i];
                break;
            }

            if (change[i] < next)
            {
                sum -= change[i];
            }
            else
            {
                sum += change[i];
            }
        }

        return sum;
    }
};
