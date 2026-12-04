# gui-bench's Qt Quick app: QML views over a small C++ backend (the spec's data, its item models
# and the shadow images). `build.sh` builds the release binary into `target/release/qt-bench`.
cmake_minimum_required(VERSION 3.21)
project(qt-bench LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(Qt6 6.5 REQUIRED COMPONENTS Gui Qml Quick QuickControls2)
qt_standard_project_setup(REQUIRES 6.5)

# The spec's data, shared by the app and its test.
add_library(bench_data STATIC src/data.cpp src/data.h src/cli.cpp src/cli.h)
target_link_libraries(bench_data PUBLIC Qt6::Core)
target_include_directories(bench_data PUBLIC src)

# The QML module: the views and the C++ types they use, linked into the app and the UI test.
qt_add_library(guibench STATIC)
set_source_files_properties(qml/Colors.qml PROPERTIES QT_QML_SINGLETON_TYPE TRUE)
file(GLOB QML_FILES RELATIVE ${CMAKE_CURRENT_SOURCE_DIR} qml/*.qml)
foreach(file ${QML_FILES})
    get_filename_component(name ${file} NAME)
    set_source_files_properties(${file} PROPERTIES QT_RESOURCE_ALIAS ${name})
endforeach()
qt_add_qml_module(guibench
    URI GuiBench
    VERSION 1.0
    RESOURCE_PREFIX /qt/qml
    OUTPUT_DIRECTORY ${CMAKE_CURRENT_BINARY_DIR}/GuiBench
    SOURCES
        src/models.cpp src/models.h
        src/shadow.cpp src/shadow.h
    QML_FILES ${QML_FILES}
)
target_link_libraries(guibench PUBLIC bench_data Qt6::Gui Qt6::Quick Qt6::QuickControls2)
target_include_directories(guibench PUBLIC src)

qt_add_executable(qt-bench src/main.cpp)
set_target_properties(qt-bench PROPERTIES MACOSX_BUNDLE FALSE WIN32_EXECUTABLE FALSE)
target_link_libraries(qt-bench PRIVATE guibench guibenchplugin)

enable_testing()
add_executable(data_test tests/data_test.cpp)
target_link_libraries(data_test PRIVATE bench_data)
add_test(NAME data COMMAND data_test)

# Drives the views offscreen: pointer, clicks and pixels at the spec's window points.
find_package(Qt6 REQUIRED COMPONENTS Test)
qt_add_executable(ui_test tests/ui_test.cpp)
set_target_properties(ui_test PROPERTIES MACOSX_BUNDLE FALSE)
target_link_libraries(ui_test PRIVATE guibench guibenchplugin Qt6::Test)
add_test(NAME ui COMMAND ui_test)
set_tests_properties(ui PROPERTIES ENVIRONMENT "QT_QPA_PLATFORM=offscreen")
