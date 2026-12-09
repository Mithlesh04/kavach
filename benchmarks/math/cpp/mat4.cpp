// Chained 4 x 4 matrix products of float matrices: a transform turned by
// a step 20 million times, and a point moved by each.
#include <cstdio>

struct Vec4 {
    float x, y, z, w;
    Vec4 operator+(const Vec4& o) const { return {x + o.x, y + o.y, z + o.z, w + o.w}; }
    Vec4 operator*(float k) const { return {x * k, y * k, z * k, w * k}; }
};

struct Mat4 {
    Vec4 c0, c1, c2, c3;
    Vec4 operator*(const Vec4& v) const { return c0 * v.x + c1 * v.y + c2 * v.z + c3 * v.w; }
    Mat4 product(const Mat4& b) const { return {*this * b.c0, *this * b.c1, *this * b.c2, *this * b.c3}; }
};

int main() {
    const float a = 0.6f, b = 0.8f;
    const Mat4 step = {{a, b, 0, 0}, {-b, a, 0, 0}, {0, 0, 1, 0}, {0.5f, 0.25f, 0, 1}};
    const Vec4 p = {1, 2, 3, 1};
    Mat4 m = {{1, 0, 0, 0}, {0, 1, 0, 0}, {0, 0, 1, 0}, {0, 0, 0, 1}};
    double total = 0.0;
    for (int i = 0; i < 20000000; i++) {
        m = step.product(m);
        total += (double)(m * p).x;
    }
    std::printf("%lld\n", (long long)total);
}
