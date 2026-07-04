#version 450

layout(location = 0) in vec3 frag_color;
layout(location = 1) in vec2 frag_tex_coord;
layout(location = 2) in vec2 v_note_size;
layout(location = 3) in vec2 win_size;
layout(location = 4) in flat uint border_width;

layout(location = 0) out vec4 out_color;

void main() {
    vec2 v_uv = frag_tex_coord;
    
    vec3 color = frag_color;
    float win_height = win_size.y;
    float win_width = win_size.x;

    float horiz_width_pixels = v_note_size.x * 0.5 * win_width;
    float vert_width_pixels = v_note_size.y * 0.5 * win_height;

    float horiz_margin = border_width / max(horiz_width_pixels, 1.0);
    float vert_margin = border_width / max(vert_width_pixels, 1.0);

    bool is_border = v_uv.x < horiz_margin || v_uv.x > (1.0 - horiz_margin) || 
                     v_uv.y < vert_margin || v_uv.y > (1.0 - vert_margin);

    if (is_border) {
        color *= 0.2;
    } else {
        float x = v_uv.x * 1.57079632679;
        color *= 1.0 + (1.0 - x * x * 0.5);
    }

    color *= color;
    out_color = vec4(color, 1.0);
}
