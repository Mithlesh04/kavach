// One thread sends 20 million integers through a lock-free ring of 1024
// slots with one producer and one consumer, as careful C++ writes one:
// the two counters on cache lines of their own, and a side that finds
// the ring full or empty yields its time slice. Main adds them up.
#include <atomic>
#include <cstdint>
#include <cstdio>
#include <thread>

constexpr int64_t N = 20'000'000;
constexpr uint64_t CAP = 1024;

struct Ring {
    int64_t slots[CAP];
    alignas(128) std::atomic<uint64_t> head{0};
    alignas(128) std::atomic<uint64_t> tail{0};
    alignas(128) std::atomic<bool> closed{false};
};

int main() {
    static Ring ring;
    std::thread producer([] {
        for (int64_t i = 0; i < N; i++) {
            uint64_t t = ring.tail.load(std::memory_order_relaxed);
            while (t - ring.head.load(std::memory_order_acquire) == CAP) {
                std::this_thread::yield();
            }
            ring.slots[t % CAP] = i;
            ring.tail.store(t + 1, std::memory_order_release);
        }
        ring.closed.store(true, std::memory_order_release);
    });
    int64_t total = 0;
    for (;;) {
        uint64_t h = ring.head.load(std::memory_order_relaxed);
        if (h == ring.tail.load(std::memory_order_acquire)) {
            if (ring.closed.load(std::memory_order_acquire) &&
                h == ring.tail.load(std::memory_order_acquire)) {
                break;
            }
            std::this_thread::yield();
            continue;
        }
        total += ring.slots[h % CAP];
        ring.head.store(h + 1, std::memory_order_release);
    }
    producer.join();
    printf("%lld\n", (long long)total);
}
