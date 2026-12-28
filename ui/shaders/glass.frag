#version 440
layout(location=0) in vec2 qt_TexCoord0;
layout(location=0) out vec4 fragColor;
layout(std140,binding=0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec2 cursor;
    float intensity;
};
layout(binding=1) uniform sampler2D source;
void main(){
    vec2 uv=qt_TexCoord0;
    vec2 d=uv-cursor;
    float shine=exp(-12.0*dot(d,d));
    vec2 edge=min(uv,1.0-uv);
    float rim=exp(-95.0*min(edge.x,edge.y));
    vec2 refracted=uv+(uv-0.5)*rim*0.032+d*shine*0.08;
    vec3 base=texture(source,clamp(refracted,0.0,1.0)).rgb;
    float a=intensity*(0.55+0.40*shine);
    fragColor=vec4((base+vec3(0.36*shine+0.42*rim))*a,a)*qt_Opacity;
}