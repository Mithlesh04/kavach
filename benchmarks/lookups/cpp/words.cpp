// Single reads from a large map with text keys: 10 million lookups at
// keys a Lehmer generator picks, over 1 million entries.
#include <cstdint>
#include <cstdio>
#include <string>
#include <unordered_map>
#include <vector>

int main() {
    std::vector<std::string> keys;
    for (int64_t i = 0; i < 1'000'000; i++) {
        keys.push_back("key-" + std::to_string(i * 7919));
    }
    std::unordered_map<std::string, int64_t> m;
    for (int64_t i = 0; i < 1'000'000; i++) {
        m[keys[i]] = i * 2 + 1;
    }
    int64_t j = 12345;
    int64_t total = 0;
    for (int64_t r = 0; r < 10'000'000; r++) {
        j = j * 48271 % 2147483647;
        auto it = m.find(keys[j % 1'000'000]);
        total += it == m.end() ? 0 : it->second;
    }
    printf("%lld\n", (long long)total);
}
