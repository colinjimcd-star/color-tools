@echo off
setlocal
cd /d "%~dp0"

if /I "%~1"=="debug" goto :clean_debug
if /I "%~1"=="all" goto :clean_all

echo ============================================
echo   Color Tools (color-tools) 编译缓存清理脚本
echo ============================================
echo.
echo   [1] 只清理 target\debug（推荐，保留 target\release\color-tools.exe）
echo   [2] 清理全部 target 目录（释放全部编译缓存）
echo   [3] 复制 color-tools.exe 到根目录后再清理全部 target 目录
echo   [0] 取消退出
echo.
set /p "choice=请输入选项 [1/2/3/0] (默认 1): "

if "%choice%"=="" set "choice=1"
if "%choice%"=="1" goto :clean_debug
if "%choice%"=="2" goto :clean_all
if "%choice%"=="3" goto :backup_and_clean_all
if "%choice%"=="0" goto :end

echo 无效选项，已取消。
goto :end

:clean_debug
if not exist "target\debug" goto :no_debug
echo 正在删除 target\debug ...
rmdir /s /q "target\debug"
echo 已清理 target\debug。
goto :done
:no_debug
echo target\debug 不存在，无需清理。
goto :done

:backup_and_clean_all
if not exist "target\release\color-tools.exe" goto :no_exe
copy /y "target\release\color-tools.exe" "color-tools.exe" >nul
echo 已将 target\release\color-tools.exe 复制到当前目录。
goto :clean_all
:no_exe
echo 未找到 target\release\color-tools.exe，跳过备份。

:clean_all
if not exist "target" goto :no_target
echo 正在删除整个 target 目录...
rmdir /s /q "target"
echo 已清理全部 target 编译缓存。
goto :done
:no_target
echo target 目录不存在，无需清理。
goto :done

:done
echo.
echo 清理完成！
if "%~1"=="" pause

:end
endlocal
