cmake_minimum_required(VERSION 3.16)
project(barracuda_core C)

set(CMAKE_C_STANDARD 11)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE Release)
endif()

# Aggressive optimization flags for bare-metal performance
set(CMAKE_C_FLAGS_RELEASE "-O3 -march=native -flto -DNDEBUG -Wall -Wextra -Wpedantic")
option(BC_SANITIZE "Enable AddressSanitizer + UBSan in debug builds" OFF)
if(BC_SANITIZE)
    set(CMAKE_C_FLAGS_DEBUG "-O0 -g -fsanitize=address,undefined -Wall -Wextra -Wpedantic")
else()
    set(CMAKE_C_FLAGS_DEBUG "-O0 -g -mavx2 -Wall -Wextra -Wpedantic")
endif()

# Detect SIMD support at configure time
include(CheckCCompilerFlag)
check_c_compiler_flag("-mavx2" HAVE_AVX2)
check_c_compiler_flag("-mavx512f" HAVE_AVX512)
check_c_compiler_flag("-mfma" HAVE_FMA)

if(HAVE_AVX2)
    add_definitions(-DBC_HAVE_AVX2)
    message(STATUS "AVX2 detected")
endif()
if(HAVE_FMA)
    add_definitions(-DBC_HAVE_FMA)
    message(STATUS "FMA detected")
endif()
if(HAVE_AVX512)
    add_definitions(-DBC_HAVE_AVX512)
    message(STATUS "AVX-512 detected")
endif()

# Include directory
include_directories(${CMAKE_SOURCE_DIR}/include)

# Compression: Zstd (libdeflate fallback). Detect BEFORE add_library so the
# BC_HAVE_ZSTD definition applies to codec.c/net_opt.c.
find_library(ZSTD_LIB zstd)
if(ZSTD_LIB)
    add_definitions(-DBC_HAVE_ZSTD)
    message(STATUS "zstd found: ${ZSTD_LIB} (compression enabled)")
else()
    message(WARNING "zstd not found - compression disabled (store-only)")
endif()

# io_uring detection (definition must precede add_library too)
if(UNIX AND NOT APPLE)
    find_library(IO_URING_LIB io_uring)
    if(IO_URING_LIB)
        add_definitions(-DBC_HAVE_IO_URING)
        message(STATUS "io_uring found: ${IO_URING_LIB}")
    else()
        message(WARNING "io_uring not found - network will use poll/epoll fallback")
    endif()
endif()

# Source files
set(CORE_SOURCES
    src/allocator.c
    src/fiber.c
    src/math.c
    src/codec.c
    src/lockfree.c
    src/io_uring_net.c
    src/anticheat.c
    src/soa.c
    src/net_opt.c
    src/world.c
    src/spatial.c
    src/inventory.c
)

# Library
add_library(barracuda_core STATIC ${CORE_SOURCES})

target_include_directories(barracuda_core PUBLIC ${CMAKE_SOURCE_DIR}/include)

# Threads
find_package(Threads REQUIRED)
target_link_libraries(barracuda_core PRIVATE Threads::Threads)

# libm for sqrtf/fabsf in math.c (not inlined in debug builds)
target_link_libraries(barracuda_core PUBLIC m)

if(ZSTD_LIB)
    target_link_libraries(barracuda_core PRIVATE ${ZSTD_LIB})
endif()
if(IO_URING_LIB)
    target_link_libraries(barracuda_core PRIVATE ${IO_URING_LIB})
endif()

# Tests
enable_testing()
if(EXISTS ${CMAKE_SOURCE_DIR}/tests/CMakeLists.txt)
    add_subdirectory(tests)
endif()