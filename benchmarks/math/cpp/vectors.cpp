// A million particles, positions and velocities as Vec3s, moved 20
// times; each round adds up the dot products.
#include <cstdio>
#include <vector>

struct Vec3 {
    double x, y, z;
    Vec3 operator+(const Vec3& o) const { return {x + o.x, y + o.y, z + o.z}; }
    Vec3 operator*(double k) const { return {x * k, y * k, z * k}; }
    double dot(const Vec3& o) const { return x * o.x + y * o.y + z * o.z; }
};

int main() {
    std::vector<Vec3> ps, vs;
    for (long long i = 0; i < 1000000; i++) {
        double f = (double)(i % 1000);
        ps.push_back({f, f * 0.5, 1.0});
        vs.push_back({1.0, f * 0.25, -f});
    }
    double total = 0.0;
    for (int round = 0; round < 20; round++) {
        for (size_t i = 0; i < ps.size(); i++) {
            ps[i] = ps[i] + vs[i] * 0.016;
            total += ps[i].dot(vs[i]);
        }
    }
    std::printf("%lld\n", (long long)(total / 1000.0));
}
