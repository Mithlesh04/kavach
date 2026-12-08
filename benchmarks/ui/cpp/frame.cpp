// A UI-like frame: the draw lists of kavach/frame.kav, built the same way.
// 16 scrolled lists side by side on a 3840 x 2160 picture, each row a
// background, a check box, a button, the row's label and the button's
// count. Each row reads two shared values, each behind its own lock, as
// Kavach's Shared is. Prints the same counts and check sum as Kavach.
#include <algorithm>
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <memory>
#include <mutex>
#include <string>
#include <vector>

const int64_t frame_height = 2160;
const int64_t columns = 16;
const int64_t column_width = 240;
const int64_t row_height = 20;
const int64_t rows_per_column = frame_height / row_height + 1;
const int64_t items_per_column = 1000;
const int64_t warm_frames = 10;
const int64_t timed_frames = 200;
const int64_t cell_width = 8;
const int64_t cell_height = 10;
const int64_t atlas_width = 128;
const int64_t atlas_height = 60;
const char* names[] = {"Invoice", "Photo", "Notes", "Report", "Budget", "Draft", "Letter", "Slides"};

struct Colour {
    float r, g, b;
};

const Colour plain{1.0f, 1.0f, 1.0f};
const Colour stripe{0.97f, 0.97f, 0.98f};
const Colour chosen{0.88f, 0.93f, 1.0f};
const Colour ticked{0.2f, 0.45f, 0.9f};
const Colour empty{0.8f, 0.8f, 0.82f};
const Colour face{0.93f, 0.94f, 0.96f};
const Colour dark{0.1f, 0.1f, 0.12f};

struct Glyph {
    float x, width, u, v;
};

struct Run {
    std::vector<Glyph> glyphs;
    int64_t width;
};

struct Rect {
    float x, y, width, height, r, g, b;
};

struct GlyphQuad {
    float x, y, width, height, u, v, r, g, b;
};

struct DrawList {
    std::vector<Rect> rows, boxes, buttons;
    std::vector<GlyphQuad> glyphs;
    int64_t runs = 0;
    int64_t reads = 0;
};

// A value behind a lock, as Kavach's Shared<T>.
template <class T>
class Shared {
public:
    explicit Shared(T v) : value(v) {}
    T get() const {
        std::lock_guard<std::mutex> hold(lock);
        return value;
    }
    template <class F>
    T update(F f) {
        std::lock_guard<std::mutex> hold(lock);
        value = f(value);
        return value;
    }

private:
    mutable std::mutex lock;
    T value;
};

struct Model {
    std::vector<Run> labels;
    std::vector<std::unique_ptr<Shared<int64_t>>> likes;
    std::vector<std::unique_ptr<Shared<bool>>> checked;
};

// Shapes ASCII text with the made-up font of kavach/frame.kav.
Run shape(const std::string& text) {
    Run run;
    int64_t x = 0;
    for (char c : text) {
        int64_t k = (int64_t)c - 32;
        int64_t advance = 5 + k % 4;
        if (k != 0) {
            run.glyphs.push_back(Glyph{(float)x, (float)(advance - 1),
                (float)(k % 16 * cell_width) / (float)atlas_width,
                (float)(k / 16 * cell_height) / (float)atlas_height});
        }
        x += advance;
    }
    run.width = x;
    return run;
}

Rect rect(int64_t x, int64_t y, int64_t width, int64_t height, const Colour& c) {
    return Rect{(float)x, (float)y, (float)width, (float)height, c.r, c.g, c.b};
}

Model model() {
    Model m;
    for (int64_t i = 0; i < columns * items_per_column; i++) {
        m.labels.push_back(shape(std::string(names[i % 8]) + " " + std::to_string(i)));
        m.likes.push_back(std::make_unique<Shared<int64_t>>(i * 37 % 1000));
        m.checked.push_back(std::make_unique<Shared<bool>>(i % 7 == 0));
    }
    return m;
}

DrawList build(const Model& m, int64_t f) {
    DrawList d;
    for (int64_t c = 0; c < columns; c++) {
        int64_t x0 = c * column_width;
        int64_t scroll = (f * 7 + c * 37) % (items_per_column * row_height);
        int64_t first = scroll / row_height;
        int64_t offset = scroll % row_height;
        for (int64_t k = 0; k < rows_per_column; k++) {
            int64_t item = c * items_per_column + (first + k) % items_per_column;
            int64_t y = k * row_height - offset;
            bool on = m.checked[item]->get();
            int64_t count = m.likes[item]->get();
            d.reads += 2;
            Colour bg = plain;
            if (on) {
                bg = chosen;
            } else if (item % 2 == 0) {
                bg = stripe;
            }
            d.rows.push_back(rect(x0, y, column_width, row_height, bg));
            d.boxes.push_back(rect(x0 + 4, y + 4, 12, 12, on ? ticked : empty));
            d.buttons.push_back(rect(x0 + 170, y + 2, 66, 16, face));
            for (const Glyph& gl : m.labels[item].glyphs) {
                d.glyphs.push_back(GlyphQuad{(float)(x0 + 22) + gl.x, (float)(y + 5), gl.width,
                    (float)cell_height, gl.u, gl.v, dark.r, dark.g, dark.b});
            }
            Run like = shape(std::to_string(count));
            int64_t left = x0 + 170 + (66 - like.width) / 2;
            for (const Glyph& gl : like.glyphs) {
                d.glyphs.push_back(GlyphQuad{(float)left + gl.x, (float)(y + 5), gl.width,
                    (float)cell_height, gl.u, gl.v, ticked.r, ticked.g, ticked.b});
            }
            d.runs += 2;
        }
    }
    return d;
}

void change(Model& m, int64_t f) {
    for (int64_t j = 0; j < 16; j++) {
        int64_t i = (f * 131 + j * 977) % (columns * items_per_column);
        m.likes[i]->update([](int64_t n) { return n + 1; });
        m.checked[i]->update([](bool b) { return !b; });
    }
}

int64_t check(const DrawList& d) {
    int64_t sum = 0;
    for (const auto* list : {&d.rows, &d.boxes, &d.buttons}) {
        for (const Rect& q : *list) {
            sum += (int64_t)q.x + (int64_t)q.y;
        }
    }
    for (const GlyphQuad& g : d.glyphs) {
        sum += (int64_t)g.x + (int64_t)g.y;
    }
    return sum;
}

int64_t at_share(const std::vector<int64_t>& sorted, int64_t share) {
    return sorted[((int64_t)sorted.size() - 1) * share / 100];
}

int main() {
    using clock = std::chrono::steady_clock;
    Model m = model();
    std::vector<int64_t> times;
    int64_t sum = 0;
    for (int64_t f = 0; f < warm_frames + timed_frames; f++) {
        auto t0 = clock::now();
        DrawList d = build(m, f);
        auto t1 = clock::now();
        if (f >= warm_frames) {
            times.push_back(std::chrono::duration_cast<std::chrono::nanoseconds>(t1 - t0).count());
            sum += check(d);
        }
        change(m, f);
    }
    DrawList last = build(m, warm_frames + timed_frames);
    size_t quads = last.rows.size() + last.boxes.size() + last.buttons.size();
    std::printf("frame: %zu rectangles, %lld text runs, %zu glyphs, %lld Shared reads\n", quads,
        (long long)last.runs, last.glyphs.size(), (long long)last.reads);
    std::printf("check: %lld\n", (long long)sum);
    std::sort(times.begin(), times.end());
    std::printf("build: median %lld us, p99 %lld us, %lld frames, one core\n",
        (long long)(at_share(times, 50) / 1000), (long long)(at_share(times, 99) / 1000),
        (long long)timed_frames);
}
