#include "zmodeler_core.hpp"
#include <fstream>
#include <sstream>
#include <filesystem>
#include <utility>
#include <stdexcept>

namespace zm {
namespace {
uint32_t parse_index(const std::string& token, size_t vertex_count) {
    const auto slash = token.find('/');
    const auto raw = token.substr(0, slash == std::string::npos ? token.size() : slash);
    const auto value = std::stoll(raw);
    if (value == 0) throw std::out_of_range("OBJ index 0");
    const auto index = value > 0 ? value - 1 : static_cast<long long>(vertex_count) + value;
    if (index < 0 || static_cast<size_t>(index) >= vertex_count) throw std::out_of_range("OBJ index");
    return static_cast<uint32_t>(index);
}
}

void make_demo_scene(Scene& scene) {
    scene = {};
    Mesh mesh;
    mesh.name = "DemoCube";
    mesh.positions = {{-1,-1,-1}, {1,-1,-1}, {1,1,-1}, {-1,1,-1}, {-1,-1,1}, {1,-1,1}, {1,1,1}, {-1,1,1}};
    mesh.faces = {{0,1,2},{0,2,3}, {4,6,5},{4,7,6}, {0,4,5},{0,5,1}, {3,2,6},{3,6,7}, {0,3,7},{0,7,4}, {1,5,6},{1,6,2}};
    scene.meshes.push_back(std::move(mesh));
}

bool import_obj(const char* path, Scene& scene, std::string& error) {
    std::ifstream in(path);
    if (!in) { error = "Cannot open OBJ"; return false; }
    Mesh mesh; mesh.name = std::filesystem::path(path).stem().string();
    std::string line;
    while (std::getline(in, line)) {
        std::istringstream s(line); std::string tag; s >> tag;
        if (tag.empty() || tag[0] == '#') continue;
        if (tag == "o" || tag == "g") {
            std::string name; std::getline(s >> std::ws, name);
            if (!name.empty() && (!mesh.positions.empty() || !mesh.faces.empty())) { scene.meshes.push_back(std::move(mesh)); mesh = Mesh{}; }
            if (!name.empty()) mesh.name = name;
        } else if (tag == "v") { Vec3 v{}; if (!(s >> v.x >> v.y >> v.z)) { error = "Invalid vertex"; return false; } mesh.positions.push_back(v); }
        else if (tag == "vt") { UV uv{}; if (!(s >> uv.u >> uv.v)) { error = "Invalid UV"; return false; } mesh.uvs.push_back(uv); }
        else if (tag == "f") {
            std::vector<std::string> vertices; std::string token; while (s >> token) vertices.push_back(token);
            if (vertices.size() < 3) { error = "Face needs at least three vertices"; return false; }
            try { const auto first = parse_index(vertices[0], mesh.positions.size()); for (size_t i = 1; i + 1 < vertices.size(); ++i) mesh.faces.push_back({first, parse_index(vertices[i], mesh.positions.size()), parse_index(vertices[i + 1], mesh.positions.size())}); }
            catch (...) { error="Invalid OBJ face"; return false; }
        }
    }
    if (!mesh.positions.empty() || !mesh.faces.empty()) scene.meshes.push_back(std::move(mesh));
    if (scene.meshes.empty()) { error = "OBJ contains no mesh data"; return false; }
    for (const auto& parsed_mesh : scene.meshes) {
        for (const auto& face : parsed_mesh.faces) {
            if (face.a >= parsed_mesh.positions.size() || face.b >= parsed_mesh.positions.size() || face.c >= parsed_mesh.positions.size()) {
                error = "Face index exceeds mesh vertex count";
                return false;
            }
        }
    }
    return true;
}

bool export_obj(const char* path, const Scene& scene, std::string& error) {
    std::ofstream out(path); if (!out) { error="Cannot create OBJ"; return false; }
    uint32_t base=1;
    for (const auto& mesh: scene.meshes) {
        out << "o " << (mesh.name.empty()?"mesh":mesh.name) << '\n';
        for (auto v: mesh.positions) out << "v "<<v.x<<' '<<v.y<<' '<<v.z<<'\n';
        for (auto uv: mesh.uvs) out << "vt "<<uv.u<<' '<<uv.v<<'\n';
        for (auto f: mesh.faces) out << "f "<<f.a+base<<' '<<f.b+base<<' '<<f.c+base<<'\n';
        base += static_cast<uint32_t>(mesh.positions.size());
    }
    if (!out) { error = "Failed while writing OBJ"; return false; }
    return true;
}
}
