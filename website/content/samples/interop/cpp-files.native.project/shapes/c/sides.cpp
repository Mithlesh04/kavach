#include <numeric>
#include <vector>
#include <shapes/sides.h>

// C++ inside, one C function outside.
extern "C" int total_sides(int squares, int triangles) {
    std::vector<int> sides(squares, SQUARE_SIDES);
    sides.insert(sides.end(), triangles, TRIANGLE_SIDES);
    return std::accumulate(sides.begin(), sides.end(), 0) * SCALE;
}
