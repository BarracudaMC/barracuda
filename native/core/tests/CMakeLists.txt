cmake_minimum_required(VERSION 3.16)

foreach(test_name allocator math codec stress opt_stress)
    add_executable(${test_name}_test ${CMAKE_CURRENT_SOURCE_DIR}/${test_name}_test.c)
    target_link_libraries(${test_name}_test PRIVATE barracuda_core)
    target_include_directories(${test_name}_test PRIVATE ${CMAKE_SOURCE_DIR}/include)
    add_test(NAME ${test_name}_test COMMAND ${test_name}_test)
endforeach()