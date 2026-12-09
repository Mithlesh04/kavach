// `particles.cpp` with each particle a struct, one after another (array
// of structs), as `kavach/particles_rows.kav` keeps them.
#include <cstdio>
#include <vector>

struct Particle {
    double x, y, z, vx, vy, vz, life, size;
};

int main() {
    std::vector<Particle> ps;
    for (long long i = 0; i < 1000000; i++) {
        double f = (double)(i % 1000);
        ps.push_back({f, 0.0, f * 0.5, 1.0, f * 0.25, -1.0, 10.0, 1.0});
    }
    const double dt = 0.016;
    for (int round = 0; round < 100; round++) {
        for (size_t i = 0; i < ps.size(); i++) {
            ps[i].x = ps[i].x + ps[i].vx * dt;
            ps[i].y = ps[i].y + ps[i].vy * dt;
            ps[i].life = ps[i].life - dt;
        }
    }
    double total = 0.0;
    for (const Particle& p : ps) {
        total = total + p.x + p.y + p.life;
    }
    std::printf("%lld\n", (long long)(total / 1000.0));
}
