#version 330 core

in vec2 TexCoord;
out vec4 FragColor;

uniform sampler2D textureSampler;
uniform vec4 color;
uniform bool useTexture;

void main() {
    if (useTexture) {
        FragColor = texture(textureSampler, TexCoord) * color;
    } else {
        FragColor = color;
    }
}