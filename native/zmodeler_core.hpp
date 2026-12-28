#pragma once
#include <cstdint>
#include <string>
#include <vector>

namespace zm {
struct Vec3 { float x{}, y{}, z{}; };
struct UV { float u{}, v{}; };
struct Face { uint32_t a{}, b{}, c{}; };
struct Mesh {
    std::string name;
    std::vector<Vec3> positions;
    std::vector<UV> uvs;
    std::vector<Face> faces;
};
struct Scene {
    std::vector<Mesh> meshes;
};

bool import_obj(const char* path, Scene& scene, std::string& error);
bool export_obj(const char* path, const Scene& scene, std::string& error);
void make_demo_scene(Scene& scene);
}
