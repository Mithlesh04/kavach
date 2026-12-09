// One game frame's scratch memory, made fresh each frame: 20,000 bodies
// move, are sorted by cell of a 64 x 64 grid (a counting sort, in four
// vectors), touching pairs in a cell become a vector of contacts, bodies
// on screen become a draw list, and a line of text is made for the screen.
// 200 frames; every temporary is dropped at its frame's end.
#include <cstdio>
#include <string>
#include <vector>

struct Vec2 {
    double x, y;
};

struct Contact {
    long long a, b;
    double depth;
};

struct Sprite {
    long long id;
    double x, y;
};

const double size = 1024.0;
const int side = 64;

static double wrap(double v) {
    if (v < 0.0) return v + size;
    if (v >= size) return v - size;
    return v;
}

static Vec2 moved(Vec2 p, Vec2 v) {
    return Vec2{wrap(p.x + v.x), wrap(p.y + v.y)};
}

int main() {
    const int n = 20000;
    std::vector<double> xs, ys, vx, vy;
    for (long long i = 0; i < n; i++) {
        xs.push_back((double)(i * 37 % 1021));
        ys.push_back((double)(i * 53 % 1019) + 0.5);
        vx.push_back((double)(i % 7 - 3) * 0.5);
        vy.push_back((double)(i % 5 - 2) * 0.75);
    }
    long long total = 0;
    for (int frame = 0; frame < 200; frame++) {
        for (int i = 0; i < n; i++) {
            Vec2 p = moved(Vec2{xs[i], ys[i]}, Vec2{vx[i], vy[i]});
            xs[i] = p.x;
            ys[i] = p.y;
        }
        std::vector<long long> starts(side * side + 1, 0);
        std::vector<long long> cell_of;
        for (int i = 0; i < n; i++) {
            long long c = (long long)(xs[i] / 16.0) + (long long)(ys[i] / 16.0) * side;
            cell_of.push_back(c);
            starts[c + 1] += 1;
        }
        std::vector<long long> fill;
        for (int c = 0; c < side * side; c++) {
            starts[c + 1] += starts[c];
            fill.push_back(starts[c]);
        }
        std::vector<long long> order(n, 0);
        for (int i = 0; i < n; i++) {
            order[fill[cell_of[i]]] = i;
            fill[cell_of[i]] += 1;
        }
        std::vector<Contact> contacts;
        for (int c = 0; c < side * side; c++) {
            for (long long j = starts[c]; j < starts[c + 1]; j++) {
                for (long long k = j + 1; k < starts[c + 1]; k++) {
                    long long a = order[j], b = order[k];
                    double dx = xs[a] - xs[b];
                    double dy = ys[a] - ys[b];
                    double d2 = dx * dx + dy * dy;
                    if (d2 < 16.0) {
                        contacts.push_back(Contact{a, b, 16.0 - d2});
                    }
                }
            }
        }
        std::vector<Sprite> sprites;
        for (int i = 0; i < n; i++) {
            if (xs[i] < 640.0 && ys[i] < 360.0) {
                sprites.push_back(Sprite{i, xs[i], ys[i]});
            }
        }
        double depth = 0.0;
        for (const auto& c : contacts) depth += c.depth;
        long long drawn = 0;
        for (const auto& s : sprites) drawn += s.id + (long long)(s.x + s.y);
        std::string hud = "frame " + std::to_string(frame) + ": " +
                          std::to_string(contacts.size()) + " contacts, " +
                          std::to_string(sprites.size()) + " sprites";
        total += (long long)depth + drawn + (long long)hud.size();
    }
    std::printf("%lld\n", total);
}
