#version 450

layout(location = 0) in vec2 v_uv;
layout(location = 1) in vec2 screen_pos;
layout(location = 2) in vec2 left_right;
layout(location = 3) flat in int ticks_height;
layout(location = 4) flat in int ticks_start;
layout(location = 5) flat in int buffer_index;
layout(location = 6) flat in int border_width;

layout(location = 0) out vec4 fsout_Color;

layout(push_constant) uniform PushConstants {
    int start_time;
    int end_time;
    int screen_width;
    int screen_height;
} consts;

// MorphisNoteGpu: {start_time, end_time, color} packed as ivec4(x, y, z, w)
// w is unused (padding)
struct MorphisNote {
    int start_time;
    int end_time;
    int color;
};

layout(set = 0, binding = 0) readonly buffer NoteArray {
    MorphisNote notes[];
} buffers[256];

const float pi = 3.1415926535897;

MorphisNote getNoteAt(int time) {
    // Binary search on the sorted note array
    int lo = 0;
    int hi = buffers[buffer_index].notes.length();

    while (lo < hi) {
        int mid = lo + (hi - lo) / 2;
        if (buffers[buffer_index].notes[mid].start_time <= time) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }

    // lo is the first note with start_time > time
    // Check if the note at lo-1 is active at this time
    MorphisNote empty;
    empty.start_time = 0;
    empty.end_time = 0;
    empty.color = -1;

    if (lo == 0) {
        return empty;
    }

    MorphisNote candidate = buffers[buffer_index].notes[lo - 1];
    if (candidate.start_time <= time && candidate.end_time > time) {
        return candidate;
    }

    return empty;
}

float ticks_to_screen_y(int ticks) {
    float screen_y = float(ticks - consts.start_time) / float(consts.end_time - consts.start_time);
    return screen_y;
}

void main()
{
    int time = ticks_start + int(ticks_height * v_uv.y);

    MorphisNote note = getNoteAt(time);

    vec3 frag_color;

    if (note.color == -1) {
        discard;
    } else {
        frag_color = vec3(((note.color >> 16) & 0xFF) / 255.0, ((note.color >> 8) & 0xFF) / 255.0, (note.color & 0xFF) / 255.0);
    }

    vec3 color = frag_color;

    // Adjust color (same as cake)
    color *= (1.0 + cos(pi * 0.5 * v_uv.x)) * 0.5;

    // Check borders
    float note_top = ticks_to_screen_y(note.start_time);
    float note_bottom = ticks_to_screen_y(note.end_time);

    float y = 1 - screen_pos.y;
    float note_top_dist = (y - note_top);
    float note_bottom_dist = (note_bottom - y);

    float note_left_dist = (screen_pos.x - left_right.x);
    float note_right_dist = (left_right.y - screen_pos.x);

    float min_x_dist = min(note_left_dist, note_right_dist) * consts.screen_width;
    float min_y_dist = min(note_top_dist, note_bottom_dist) * consts.screen_height;
    float min_dist = min(min_x_dist, min_y_dist);

    if(min_dist < border_width) {
        color = frag_color * 0.2;
    }

    // Square for SRGB
    color *= color;
    fsout_Color = vec4(color, 1);
}
