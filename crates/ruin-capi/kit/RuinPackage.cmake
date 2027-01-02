# Links Ruin from a package that someone built for the platform (docs/consoles.md in Ruin's repository):
#
#   include(ruin-kit/cmake/RuinPackage.cmake)
#   ruin_add_package(ruin PACKAGE path/to/package PLATFORM windows-x86_64 CONFIGURATION release)
#   target_link_libraries(game PRIVATE ruin)
#
# PLATFORM and CONFIGURATION are what the game is being built for, in the words that the package was made with. FEATURES
# names those that the game can't do without. The header is the kit's, the library the package's, and anything about the
# package that doesn't fit stops the configuration here, before a compiler or a player finds out. There's no other library
# to fall back on, on purpose: one for a desktop would only hide that the right one is missing.

cmake_minimum_required(VERSION 3.19)

get_filename_component(RUIN_KIT_DIR "${CMAKE_CURRENT_LIST_DIR}/.." ABSOLUTE)

# Reads a value from a manifest into `out`, or stops.
function(_ruin_read out manifest json)
  string(JSON value ERROR_VARIABLE error GET "${json}" ${ARGN})
  if(error)
    message(FATAL_ERROR "Ruin: ${manifest} can't be read: ${error}")
  endif()
  set(${out} "${value}" PARENT_SCOPE)
endfunction()

# Reads a list of texts into `out`.
function(_ruin_read_list out manifest json name)
  _ruin_read(ignored "${manifest}" "${json}" ${name})
  string(JSON count LENGTH "${json}" ${name})
  set(values)
  if(count GREATER 0)
    math(EXPR last "${count} - 1")
    foreach(i RANGE ${last})
      _ruin_read(value "${manifest}" "${json}" ${name} ${i})
      list(APPEND values "${value}")
    endforeach()
  endif()
  set(${out} "${values}" PARENT_SCOPE)
endfunction()

function(ruin_add_package target)
  cmake_parse_arguments(PARSE_ARGV 1 want "" "PACKAGE;PLATFORM;CONFIGURATION" "FEATURES")
  if(want_UNPARSED_ARGUMENTS)
    message(FATAL_ERROR "Ruin: ruin_add_package doesn't know ${want_UNPARSED_ARGUMENTS}")
  endif()
  foreach(name PACKAGE PLATFORM CONFIGURATION)
    if(NOT want_${name})
      message(FATAL_ERROR "Ruin: ruin_add_package needs ${name}")
    endif()
  endforeach()

  get_filename_component(package "${want_PACKAGE}" ABSOLUTE)
  set(manifest "${package}/ruin-package.json")
  if(NOT EXISTS "${manifest}")
    message(FATAL_ERROR
      "Ruin: there's no package for ${want_PLATFORM} at ${package} (it has no ruin-package.json). "
      "Whoever builds Ruin for the platform makes one with `cargo xtask package`")
  endif()
  set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${manifest}")
  file(READ "${manifest}" its)
  file(READ "${RUIN_KIT_DIR}/ruin-kit.json" ours)

  foreach(name format ruin abi)
    _ruin_read(have "${manifest}" "${its}" ${name})
    _ruin_read(need "${RUIN_KIT_DIR}/ruin-kit.json" "${ours}" ${name})
    if(NOT have STREQUAL need)
      set(what_format "manifest format")
      set(what_ruin "Ruin")
      set(what_abi "C API (RUIN_ABI_VERSION)")
      message(FATAL_ERROR
        "Ruin: the package at ${package} is ${what_${name}} ${have}, and this kit is ${what_${name}} ${need}. "
        "Take both from the same version of Ruin")
    endif()
  endforeach()

  foreach(name platform configuration)
    string(TOUPPER ${name} upper)
    _ruin_read(have "${manifest}" "${its}" ${name})
    if(NOT have STREQUAL want_${upper})
      message(FATAL_ERROR
        "Ruin: the package at ${package} is for the ${name} ${have}, not ${want_${upper}}")
    endif()
  endforeach()

  # The same version can still be two commits: the header and the shaders have to be the very same files.
  string(JSON count LENGTH "${ours}" interface)
  math(EXPR last "${count} - 1")
  foreach(i RANGE ${last})
    string(JSON file MEMBER "${ours}" interface ${i})
    string(JSON need GET "${ours}" interface "${file}")
    _ruin_read(have "${manifest}" "${its}" interface "${file}")
    # With LF alone: source control may have given the text this computer's line ends.
    file(READ "${RUIN_KIT_DIR}/${file}" real)
    string(REPLACE "\r" "" real "${real}")
    string(SHA256 real "${real}")
    if(NOT real STREQUAL need)
      message(FATAL_ERROR "Ruin: ${RUIN_KIT_DIR}/${file} was changed since the kit was made")
    endif()
    if(NOT have STREQUAL need)
      message(FATAL_ERROR
        "Ruin: the package at ${package} was built with another ${file} than this kit's. "
        "Take both from the same commit of Ruin")
    endif()
  endforeach()

  _ruin_read(panic "${manifest}" "${its}" panic)
  if(NOT panic STREQUAL "unwind")
    message(FATAL_ERROR
      "Ruin: the package at ${package} was built with panic = \"${panic}\", which would end the game where "
      "\"unwind\" fails one call")
  endif()

  _ruin_read_list(features "${manifest}" "${its}" features)
  foreach(feature IN LISTS want_FEATURES)
    if(NOT feature IN_LIST features)
      message(FATAL_ERROR "Ruin: the library at ${package} was built without the feature ${feature}")
    endif()
  endforeach()

  # The library has to be in the package: a path that leads out of it is someone's own disk.
  _ruin_read(library "${manifest}" "${its}" library)
  if(IS_ABSOLUTE "${library}" OR library MATCHES "(^|/)\\.\\.(/|$)")
    message(FATAL_ERROR "Ruin: ${manifest} names a library outside its package: ${library}")
  endif()
  if(NOT EXISTS "${package}/${library}")
    message(FATAL_ERROR "Ruin: the package at ${package} has no ${library}, which its manifest names")
  endif()
  _ruin_read(need "${manifest}" "${its}" library_sha256)
  file(SHA256 "${package}/${library}" have)
  if(NOT have STREQUAL need)
    message(FATAL_ERROR
      "Ruin: ${package}/${library} isn't the library that its manifest is about: its SHA-256 is ${have}, not ${need}")
  endif()
  set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${package}/${library}")

  _ruin_read_list(system_libraries "${manifest}" "${its}" system_libraries)
  _ruin_read_list(link_options "${manifest}" "${its}" link_options)
  add_library(${target} STATIC IMPORTED GLOBAL)
  set_target_properties(${target} PROPERTIES
    IMPORTED_LOCATION "${package}/${library}"
    INTERFACE_INCLUDE_DIRECTORIES "${RUIN_KIT_DIR}/include"
    INTERFACE_LINK_LIBRARIES "${system_libraries}"
    INTERFACE_LINK_OPTIONS "${link_options}")
  _ruin_read(version "${manifest}" "${its}" ruin)
  _ruin_read(built "${manifest}" "${its}" target)
  message(STATUS
    "Ruin ${version} for ${want_PLATFORM}, ${want_CONFIGURATION} (built for ${built}): ${package}/${library}")
endfunction()
