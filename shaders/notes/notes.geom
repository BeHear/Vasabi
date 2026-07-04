#version 450 core

layout(points) in;
layout(triangle_strip, max_vertices = 4) out;

layout(location = 0) in vec2 start_length[];
layout(location = 1) in uint key_color[];
layout(location = 2) in uint border_width_in[];

layout(location = 0) out vec3 frag_color;
layout(location = 1) out vec2 frag_tex_coord;
layout(location = 2) out vec2 v_note_size;
layout(location = 3) out vec2 win_size;
layout(location = 4) out uint border_width;

layout(push_constant) uniform PushConstants {
    float height_time;
    float win_width;
    float win_height;
} consts;

struct KeyPosition {
    float left;
    float right;
};

layout(set = 0, binding = 0) uniform Keys {
    KeyPosition key_positions[256];
};

void main()
{
    float inv_height_time = 1.0 / consts.height_time;
    float start = start_length[0].x * inv_height_time;
    float len = start_length[0].y * inv_height_time;
    float end = min(1.5, start + len);
    
    if (end < 0.0 || start > 1.5) {
        return;
    }
    
    start = max(start, -1.0);
    end = min(end, 1.5);
    
    if (start >= end) {
        return;
    }
    
    float start_ndc = start * -2.0 + 1.0;
    float end_ndc = end * -2.0 + 1.0;

    uint key = key_color[0] & 0xFF;
    uint col_int = key_color[0] >> 8;

    vec3 color = vec3(
        float((col_int >> 16) & 0xFF) / 255.0,
        float((col_int >> 8) & 0xFF) / 255.0,
        float(col_int & 0xFF) / 255.0
    );

    KeyPosition key_pos = key_positions[key];

    float left = key_pos.left * 2.0 - 1.0;
    float right = key_pos.right * 2.0 - 1.0;
    
    if (left >= right) {
        return;
    }
    
    float note_height = start_ndc - end_ndc;
    
    vec2 note_size_out = vec2(right - left, note_height);
    vec2 win_size_out = vec2(consts.win_width, consts.win_height);

    gl_Position = vec4(left, start_ndc, 0.0, 1.0);
    frag_color = color;
    frag_tex_coord = vec2(0.0, 0.0);
    v_note_size = note_size_out;
    win_size = win_size_out;
    border_width = border_width_in[0];
    EmitVertex();

    gl_Position = vec4(right, start_ndc, 0.0, 1.0);
    frag_color = color;
    frag_tex_coord = vec2(1.0, 0.0);
    v_note_size = note_size_out;
    win_size = win_size_out;
    border_width = border_width_in[0];
    EmitVertex();

    gl_Position = vec4(left, end_ndc, 0.0, 1.0);
    frag_color = color;
    frag_tex_coord = vec2(0.0, 1.0);
    v_note_size = note_size_out;
    win_size = win_size_out;
    border_width = border_width_in[0];
    EmitVertex();

    gl_Position = vec4(right, end_ndc, 0.0, 1.0);
    frag_color = color;
    frag_tex_coord = vec2(1.0, 1.0);
    v_note_size = note_size_out;
    win_size = win_size_out;
    border_width = border_width_in[0];
    EmitVertex();

    EndPrimitive();
}
