#include "zmodeler_core.hpp"
#include <jni.h>
#include <GLES3/gl3.h>
#include <android/log.h>
#include <algorithm>
#include <cmath>
#include <mutex>
#include <utility>
#include <vector>

namespace {
constexpr char LOG_TAG[] = "ZModelerNative";
std::mutex state_mutex;
zm::Scene scene;
GLuint program = 0, vertex_buffer = 0;
int width = 1, height = 1;
float yaw = 0.7f, pitch = 0.45f, distance = 5.0f, pan_x = 0.0f, pan_y = 0.0f;
bool wireframe = false, show_grid = true;
const char* vertex_src = "#version 300 es\nlayout(location=0) in vec3 p; uniform mat4 mvp; void main(){gl_Position=mvp*vec4(p,1.0);}";
const char* fragment_src = "#version 300 es\nprecision mediump float; uniform vec4 u_color; out vec4 c; void main(){c=u_color;}";
GLuint shader(GLenum type, const char* source) { GLuint s=glCreateShader(type); glShaderSource(s,1,&source,nullptr); glCompileShader(s); GLint ok=0; glGetShaderiv(s,GL_COMPILE_STATUS,&ok); if(!ok){char log[512]{};glGetShaderInfoLog(s,sizeof(log),nullptr,log);__android_log_print(ANDROID_LOG_ERROR,LOG_TAG,"shader compile failed: %s",log);glDeleteShader(s);return 0;} return s; }
void identity(float* m){std::fill(m,m+16,0.f);m[0]=m[5]=m[10]=m[15]=1.f;}
void mul(float* out,const float* a,const float* b){float r[16]{};for(int c=0;c<4;c++)for(int row=0;row<4;row++)for(int k=0;k<4;k++)r[c*4+row]+=a[k*4+row]*b[c*4+k];std::copy(r,r+16,out);}
void projection(float* m,float aspect){std::fill(m,m+16,0.f);float f=1.f/std::tan(.5f);m[0]=f/aspect;m[5]=f;m[10]=-1.001f;m[11]=-1.f;m[14]=-.2001f;}
void view(float* m){float cp=std::cos(pitch), ex=distance*cp*std::sin(yaw), ey=distance*std::sin(pitch), ez=distance*cp*std::cos(yaw);float l=std::sqrt(ex*ex+ey*ey+ez*ez);float fx=-ex/l,fy=-ey/l,fz=-ez/l;float sx=fz,sz=-fx,sl=std::sqrt(sx*sx+sz*sz),rx=sx/sl,rz=sz/sl;float ux=-rz*fy,uy=rz*fx-rx*fz,uz=rx*fy;identity(m);m[0]=rx;m[8]=rz;m[1]=ux;m[5]=uy;m[9]=uz;m[2]=-fx;m[6]=-fy;m[10]=-fz;m[12]=pan_x;m[13]=pan_y;}
void ensure_scene(){if(scene.meshes.empty())zm::make_demo_scene(scene);}
void add_line(std::vector<float>& v,float x1,float y1,float z1,float x2,float y2,float z2){v.insert(v.end(),{x1,y1,z1,x2,y2,z2});}
}
extern "C" JNIEXPORT jstring JNICALL Java_com_example_zmodeler_MainActivity_nativeStatus(JNIEnv* e,jobject){return e->NewStringUTF("Native ARM64 engine ready — OpenGL ES 3");}
extern "C" JNIEXPORT void JNICALL Java_com_example_zmodeler_MainActivity_nativeSurfaceCreated(JNIEnv*,jobject){std::lock_guard<std::mutex> lock(state_mutex);ensure_scene();if(program)glDeleteProgram(program);if(vertex_buffer)glDeleteBuffers(1,&vertex_buffer);GLuint vs=shader(GL_VERTEX_SHADER,vertex_src),fs=shader(GL_FRAGMENT_SHADER,fragment_src);if(!vs||!fs)return;program=glCreateProgram();glAttachShader(program,vs);glAttachShader(program,fs);glLinkProgram(program);GLint linked=GL_FALSE;glGetProgramiv(program,GL_LINK_STATUS,&linked);if(linked!=GL_TRUE){char log[512]{};glGetProgramInfoLog(program,sizeof(log),nullptr,log);__android_log_print(ANDROID_LOG_ERROR,LOG_TAG,"program link failed: %s",log);glDeleteProgram(program);program=0;}glDeleteShader(vs);glDeleteShader(fs);glGenBuffers(1,&vertex_buffer);glEnable(GL_DEPTH_TEST);glClearColor(.07f,.08f,.1f,1.f);}
extern "C" JNIEXPORT void JNICALL Java_com_example_zmodeler_MainActivity_nativeSurfaceChanged(JNIEnv*,jobject,jint w,jint h){std::lock_guard<std::mutex> lock(state_mutex);width=std::max(1,(int)w);height=std::max(1,(int)h);glViewport(0,0,width,height);}
extern "C" JNIEXPORT void JNICALL Java_com_example_zmodeler_MainActivity_nativeDrawFrame(JNIEnv*,jobject){std::lock_guard<std::mutex> lock(state_mutex);ensure_scene();glClear(GL_COLOR_BUFFER_BIT|GL_DEPTH_BUFFER_BIT);if(!program || vertex_buffer == 0)return;float p[16],v[16],mvp[16];projection(p,(float)width/height);view(v);mul(mvp,p,v);glUseProgram(program);glUniformMatrix4fv(glGetUniformLocation(program,"mvp"),1,GL_FALSE,mvp);glUniform4f(glGetUniformLocation(program,"u_color"),.25f,.65f,.95f,1.f);std::vector<float> vertices;if(show_grid){for(int i=-10;i<=10;i++){add_line(vertices,(float)i/2,-1,0,(float)i/2,1,0);add_line(vertices,-5,0,(float)i/2,5,0,(float)i/2);}}for(const auto& mesh:scene.meshes) for(const auto& f:mesh.faces) {
    const auto& a=mesh.positions[f.a]; const auto& b=mesh.positions[f.b]; const auto& c=mesh.positions[f.c];
    if (wireframe) { add_line(vertices,a.x,a.y,a.z,b.x,b.y,b.z); add_line(vertices,b.x,b.y,b.z,c.x,c.y,c.z); add_line(vertices,c.x,c.y,c.z,a.x,a.y,a.z); }
    else { vertices.insert(vertices.end(),{a.x,a.y,a.z,b.x,b.y,b.z,c.x,c.y,c.z}); }
}glBindBuffer(GL_ARRAY_BUFFER,vertex_buffer);glBufferData(GL_ARRAY_BUFFER,vertices.size()*sizeof(float),vertices.data(),GL_STREAM_DRAW);glEnableVertexAttribArray(0);glVertexAttribPointer(0,3,GL_FLOAT,GL_FALSE,0,nullptr);const GLsizei grid_vertices = show_grid ? 84 : 0; const GLsizei mesh_vertices = static_cast<GLsizei>(vertices.size() / 3) - grid_vertices; if (show_grid) glDrawArrays(GL_LINES, 0, grid_vertices); if (mesh_vertices > 0) glDrawArrays(wireframe ? GL_LINES : GL_TRIANGLES, grid_vertices, mesh_vertices); glBindBuffer(GL_ARRAY_BUFFER, 0);}
extern "C" JNIEXPORT void JNICALL Java_com_example_zmodeler_MainActivity_nativeOrbit(JNIEnv*,jobject,jfloat dx,jfloat dy){std::lock_guard<std::mutex> lock(state_mutex);yaw+=dx*.01f;pitch=std::clamp(pitch+dy*.01f,-1.45f,1.45f);}
extern "C" JNIEXPORT void JNICALL Java_com_example_zmodeler_MainActivity_nativePan(JNIEnv*,jobject,jfloat dx,jfloat dy){std::lock_guard<std::mutex> lock(state_mutex);pan_x+=dx*.003f;pan_y-=dy*.003f;}
extern "C" JNIEXPORT void JNICALL Java_com_example_zmodeler_MainActivity_nativeZoom(JNIEnv*,jobject,jfloat amount){std::lock_guard<std::mutex> lock(state_mutex);distance=std::clamp(distance+amount*.01f,1.5f,30.f);}
extern "C" JNIEXPORT void JNICALL Java_com_example_zmodeler_MainActivity_nativeResetCamera(JNIEnv*,jobject){std::lock_guard<std::mutex> lock(state_mutex);yaw=.7f;pitch=.45f;distance=5.f;pan_x=pan_y=0.f;}
extern "C" JNIEXPORT void JNICALL Java_com_example_zmodeler_MainActivity_nativeToggleGrid(JNIEnv*,jobject){std::lock_guard<std::mutex> lock(state_mutex);show_grid=!show_grid;}
extern "C" JNIEXPORT void JNICALL Java_com_example_zmodeler_MainActivity_nativeToggleWireframe(JNIEnv*,jobject){std::lock_guard<std::mutex> lock(state_mutex);wireframe=!wireframe;}
extern "C" JNIEXPORT jboolean JNICALL Java_com_example_zmodeler_MainActivity_nativeLoadObj(JNIEnv* e,jobject,jstring path){const char*p=e->GetStringUTFChars(path,nullptr);zm::Scene loaded;std::string error;bool ok=zm::import_obj(p,loaded,error);e->ReleaseStringUTFChars(path,p);if(ok){std::lock_guard<std::mutex> lock(state_mutex);scene=std::move(loaded);}return ok?JNI_TRUE:JNI_FALSE;}
extern "C" JNIEXPORT jboolean JNICALL Java_com_example_zmodeler_MainActivity_nativeSaveObj(JNIEnv* e,jobject,jstring path){const char*p=e->GetStringUTFChars(path,nullptr);std::string error;std::lock_guard<std::mutex> lock(state_mutex);bool ok=zm::export_obj(p,scene,error);e->ReleaseStringUTFChars(path,p);return ok?JNI_TRUE:JNI_FALSE;}
