if (NOT EXISTS "C:/Users/amani/road_intersection/target/debug/build/sdl2-sys-bc53a1077a3ca102/out/build/install_manifest.txt")
    message(FATAL_ERROR "Cannot find install manifest: \"C:/Users/amani/road_intersection/target/debug/build/sdl2-sys-bc53a1077a3ca102/out/build/install_manifest.txt\"")
endif(NOT EXISTS "C:/Users/amani/road_intersection/target/debug/build/sdl2-sys-bc53a1077a3ca102/out/build/install_manifest.txt")

file(READ "C:/Users/amani/road_intersection/target/debug/build/sdl2-sys-bc53a1077a3ca102/out/build/install_manifest.txt" files)
string(REGEX REPLACE "\n" ";" files "${files}")
foreach (file ${files})
    message(STATUS "Uninstalling \"$ENV{DESTDIR}${file}\"")
    execute_process(
        COMMAND C:/Users/amani/scoop/apps/mingw-winlibs/current/bin/cmake.exe -E remove "$ENV{DESTDIR}${file}"
        OUTPUT_VARIABLE rm_out
        RESULT_VARIABLE rm_retval
    )
    if(NOT ${rm_retval} EQUAL 0)
        message(FATAL_ERROR "Problem when removing \"$ENV{DESTDIR}${file}\"")
    endif (NOT ${rm_retval} EQUAL 0)
endforeach(file)

