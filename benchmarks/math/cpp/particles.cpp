// A million particles of eight fields, moved 100 times: each round reads
// and changes five of the fields. Each field in an array of its own
// (struct of arrays), as `kavach/particles.kav` keeps them with
// `Columns`.
#include <cstdio>
#include <vector>

struct Particles {
    std::vector<double> x, y, z, vx, vy, vz, life, size;
    void push(double px, double py, double pz, double qx, double qy, double qz, double l, double s) {
        x.push_back(px); y.push_back(py); z.push_back(pz);
        vx.push_back(qx); vy.push_back(qy); vz.push_back(qz);
        life.push_back(l); size.push_back(s);
    }
};

int main() {
    Particles ps;
    for (long long i = 0; i < 1000000; i++) {
        double f = (double)(i % 1000);
        ps.push(f, 0.0, f * 0.5, 1.0, f * 0.25, -1.0, 10.0, 1.0);
    }
    const double dt = 0.016;
    size_t n = ps.x.size();
    for (int round = 0; round < 100; round++) {
        for (size_t i = 0; i < n; i++) {
            ps.x[i] = ps.x[i] + ps.vx[i] * dt;
            ps.y[i] = ps.y[i] + ps.vy[i] * dt;
            ps.life[i] = ps.life[i] - dt;
        }
    }
    double total = 0.0;
    for (size_t i = 0; i < n; i++) {
        total = total + ps.x[i] + ps.y[i] + ps.life[i];
    }
    std::printf("%lld\n", (long long)(total / 1000.0));
}
