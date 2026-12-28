#include "zmodeler_core.hpp"
#include <cassert>
#include <filesystem>
#include <fstream>
#include <string>

int main() {
    const auto dir = std::filesystem::temp_directory_path();
    const auto input = dir / "zm_test.obj";
    const auto output = dir / "zm_test_out.obj";
    {
        std::ofstream file(input);
        file << "# quad with negative indices\n"
             << "o quad\n"
             << "v 0 0 0\n" << "v 1 0 0\n" << "v 1 1 0\n" << "v 0 1 0\n"
             << "vt 0 0\nvt 1 0\nvt 1 1\nvt 0 1\n"
             << "f -4/-4 -3/-3 -2/-2 -1/-1\n";
    }
    zm::Scene scene;
    std::string error;
    assert(zm::import_obj(input.c_str(), scene, error));
    assert(scene.meshes.size() == 1);
    assert(scene.meshes[0].positions.size() == 4);
    assert(scene.meshes[0].faces.size() == 2);
    assert(zm::export_obj(output.c_str(), scene, error));
    assert(std::filesystem::file_size(output) > 0);
    return 0;
}
