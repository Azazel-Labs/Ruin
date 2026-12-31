# The kit's samples, linked to a package:
#
#   cmake -S samples -B build -DRUIN_PACKAGE=path/to/package -DRUIN_PLATFORM=windows-x86_64
#   cmake --build build --config Release
#   ctest --test-dir build -C Release
#
# On another platform, give CMake that platform's toolchain file, as for any program.
cmake_minimum_required(VERSION 3.19)
project(RuinSamples C CXX)

set(RUIN_PACKAGE "" CACHE PATH "The folder of a package of Ruin, with its ruin-package.json")
set(RUIN_PLATFORM "" CACHE STRING "The platform this is built for, in the package's words")
set(RUIN_CONFIGURATION "release" CACHE STRING "The configuration of the library, in the package's words")

if(NOT CMAKE_BUILD_TYPE AND NOT CMAKE_CONFIGURATION_TYPES)
  set(CMAKE_BUILD_TYPE Release)
endif()
set(CMAKE_C_STANDARD 99)
set(CMAKE_CXX_STANDARD 11)
# Rust's own is the release one, whichever configuration the samples are.
set(CMAKE_MSVC_RUNTIME_LIBRARY MultiThreadedDLL)

include("${CMAKE_CURRENT_LIST_DIR}/../cmake/RuinPackage.cmake")
ruin_add_package(ruin
  PACKAGE "${RUIN_PACKAGE}" PLATFORM "${RUIN_PLATFORM}" CONFIGURATION "${RUIN_CONFIGURATION}")

# first.c is the one to run first: it needs the least of a platform.
enable_testing()
file(MAKE_DIRECTORY "${CMAKE_CURRENT_BINARY_DIR}/empty")
foreach(sample first.c main.c jobs.c menu.cpp by_name.cpp element.cpp)
  get_filename_component(name ${sample} NAME_WE)
  add_executable(ruin-${name} ${sample})
  target_link_libraries(ruin-${name} PRIVATE ruin)
  target_compile_definitions(ruin-${name} PRIVATE RUIN_KIT)
  if(MSVC)
    target_compile_definitions(ruin-${name} PRIVATE _CRT_SECURE_NO_WARNINGS)
  endif()
  add_test(NAME ${name} COMMAND ruin-${name} WORKING_DIRECTORY "${CMAKE_CURRENT_BINARY_DIR}/empty")
endforeach()
# What ruin_by_name.hpp and ruin_element.hpp need.
set_target_properties(ruin-by_name ruin-element PROPERTIES CXX_STANDARD 17 CXX_STANDARD_REQUIRED ON)
