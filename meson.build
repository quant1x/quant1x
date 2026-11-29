# 版本号不在此硬编码: 取最近一次 git tag(与 CMake 的 get_latest_git_tag_info 同源),
# 去掉前缀 v. project() 必须是首条语句, 故 run_command 直接写在参数里;
# 无 tag(如源码包)时为空串, 由下面的 _parts 退化为 0.0.0.
project('quant1x', 'cpp',
  version: run_command('git', 'describe', '--tags', '--abbrev=0', check: false).stdout().strip().replace('v', ''),
  default_options: [
    'cpp_std=c++20',
    'warning_level=1',
    'b_ndebug=if-release',
  ])

# 依赖全部来自 Conan（third_party 已移除）。构建前先执行：
#   conan install . -of build-meson -pr:h conan/profiles/windows-msvc-static \
#       -pr:b default -s build_type=Release --build=missing \
#       -g MesonToolchain -g PkgConfigDeps
#   meson setup build-meson --native-file build-meson/conan_meson_native.ini

cpp = meson.get_compiler('cpp')

deps = [
  dependency('fmt', method: 'pkg-config'),
  dependency('spdlog', method: 'pkg-config'),
  dependency('asio', method: 'pkg-config'),
  dependency('pfr', method: 'pkg-config'),
  dependency('backward-cpp', method: 'pkg-config'),
  dependency('bshoshany-thread-pool', method: 'pkg-config'),
  dependency('croncpp', method: 'pkg-config'),
  dependency('csv2', method: 'pkg-config'),
  dependency('date', method: 'pkg-config'),
  dependency('cpp-httplib', method: 'pkg-config'),
  dependency('magic_enum', method: 'pkg-config'),
  dependency('mio', method: 'pkg-config'),
  dependency('nlohmann_json', method: 'pkg-config'),
  dependency('tsl-robin-map', method: 'pkg-config'),
  dependency('protobuf', method: 'pkg-config'),
  dependency('xtensor', method: 'pkg-config'),
  dependency('cpr', method: 'pkg-config'),
  dependency('openssl', method: 'pkg-config'),
  dependency('zlib', method: 'pkg-config'),
  dependency('minizip', method: 'pkg-config'),
  dependency('libiconv', method: 'pkg-config'),
  dependency('yaml-cpp', method: 'pkg-config'),
  dependency('capnp', method: 'pkg-config'),
]

cpp_args = []
if cpp.get_id() == 'msvc'
  cpp_args += ['/utf-8', '/bigobj', '/EHsc', '/DSPDLOG_HEADER_ONLY']
else
  cpp_args += ['-DSPDLOG_HEADER_ONLY']
endif

inc = include_directories('.')

# mpb：quant1x 组织内的多语言进度条库，与本仓库同级（默认 ../mpb）
mpb_inc = include_directories('../mpb')
mpb_lib = static_library('mpb', files(
  '../mpb/format.cpp',
  '../mpb/style.cpp',
  '../mpb/term_like.cpp',
  '../mpb/in_memory.cpp',
  '../mpb/state.cpp',
  '../mpb/draw_target.cpp',
  '../mpb/multi.cpp',
  '../mpb/progress_bar.cpp',
  '../mpb/platform.cpp',
), include_directories: mpb_inc, cpp_args: cpp_args)
mpb_dep = declare_dependency(link_with: mpb_lib, include_directories: mpb_inc)

build_deps = deps + [mpb_dep]

quant1x_sources = files(
  'quant1x/base/strings.cpp',
  'quant1x/base/time.cpp',
  'quant1x/base/filesystem.cpp',
  'quant1x/base/util.cpp',
  'quant1x/base/numeric.cpp',
  'quant1x/base/safe.cpp',
  'quant1x/base/simd.cpp',
  'quant1x/base/cpu_info.cpp',
  'quant1x/base/affinity.cpp',
  'quant1x/base/globmatch.cpp',
  'quant1x/base/argparser/spec.cpp',
  'quant1x/base/argparser/error.cpp',
  'quant1x/base/argparser/parser.cpp',
  'quant1x/base/argparser/help.cpp',
  'quant1x/base/argparser/complete.cpp',
  'quant1x/core/base.cpp',
  'quant1x/runtime/core.cpp',
  'quant1x/runtime/crash.cpp',
  'quant1x/runtime/scheduler.cpp',
  'quant1x/io/http.cpp',
  'quant1x/log/router_sink.cpp',
  'quant1x/log/lazy_daily_sink.cpp',
  'quant1x/encoding/charsets.cpp',
  'quant1x/encoding/json.cpp',
  'quant1x/pandas/rule.cpp',
  'quant1x/contrib/data/tdx/client.cpp',
  'quant1x/contrib/data/tdx/config.cpp',
  'quant1x/contrib/data/tdx/protocol.cpp',
  'quant1x/config/base.cpp',
  'quant1x/config/cache.cpp',
  'quant1x/config/trading_session.cpp',
  'quant1x/config/trader_parameter.cpp',
  'quant1x/config/strategy_parameter.cpp',
  'quant1x/cache.cpp',
  'quant1x/command.cpp',
  'quant1x/formula.cpp',
  'quant1x/backtest/backtest.cpp',
  'quant1x/backtest/position.cpp',
  'quant1x/backtest/order.cpp',
  'quant1x/backtest/stats.cpp',
  'quant1x/backtest/trade.cpp',
  'quant1x/data/adapter.cpp',
  'quant1x/data/cache.cpp',
  'quant1x/data/market.cpp',
  'quant1x/contrib/data/tdx/xdxr.cpp',
  'quant1x/contrib/data/tdx/bar_raw.cpp',
  'quant1x/contrib/data/tdx/bar.cpp',
  'quant1x/contrib/data/tdx/trans.cpp',
  'quant1x/contrib/data/tdx/minute.cpp',
  'quant1x/contrib/data/tdx/chips.cpp',
  'quant1x/contrib/data/tdx/bar_minute.cpp',
  'quant1x/contrib/data/tdx/instruments.cpp',
  'quant1x/contrib/data/tdx/datasource.cpp',
  'quant1x/contrib/data/tdx/sector.cpp',
  'quant1x/data/meta/timestamp.cpp',
  'quant1x/data/meta/calendar.cpp',
  'quant1x/data/meta/session.cpp',
  'quant1x/factors/f10.cpp',
  'quant1x/factors/share_holder.cpp',
  'quant1x/factors/history.cpp',
  'quant1x/factors/notice.cpp',
  'quant1x/factors/financial_report.cpp',
  'quant1x/factors/safety_score.cpp',
  'quant1x/ta/trend.cpp',
  'quant1x/ta/waves.cpp',
  'quant1x/realtime/snapshot.cpp',
  'quant1x/plugins/plugin_loader.cpp',
  'quant1x/engine/rule_engine.cpp',
  'quant1x/engine/strategy.cpp',
  'quant1x/trader/fee.cpp',
  'quant1x/trader/order.cpp',
  'quant1x/trader/account.cpp',
  'quant1x/trader/trader.cpp',
  'quant1x/trader/holding.cpp',
  'quant1x/trader/order_cache.cpp',
  'quant1x/trader/position.cpp',
  'quant1x/trader/tracker.cpp',
  'quant1x/trader/order_state.cpp',
  'quant1x/app.cpp',
  'quant1x/learn/fpgrowth/fp_growth.cpp',
  'quant1x/learn/fpgrowth/fp_growth_core.cpp',
  'quant1x/distributed/id/crc32.cpp',
  'quant1x/distributed/id/error.cpp',
  'quant1x/distributed/id/id.cpp',
  'quant1x/distributed/id/state_store.cpp',
  'quant1x/distributed/id/hlc.cpp',
  'quant1x/distributed/id/queue.cpp',
  'quant1x/distributed/id/generator.cpp',
  'quant1x/proto/chips.pb.cc',
  'quant1x/proto/xdxr.pb.cc',
  'user/strategy-no0.cpp',
  'user/no0.cpp',
)

if host_machine.system() == 'windows'
  quant1x_sources += files('quant1x/runtime/daemon_service.cpp')
elif host_machine.system() == 'darwin'
  quant1x_sources += files('quant1x/runtime/daemon_macosx.cpp')
elif host_machine.system() == 'linux'
  quant1x_sources += files('quant1x/runtime/daemon_systemd.cpp')
endif

quant1x_lib = static_library('quant1x', quant1x_sources,
  include_directories: inc,
  dependencies: build_deps,
  cpp_args: cpp_args,
  install: true)

quant1x_dep = declare_dependency(
  link_with: quant1x_lib,
  include_directories: inc,
  dependencies: build_deps)

# 对外头文件: 只装 .h/.hpp, 与 CMake 的 install(DIRECTORY quant1x/ ... FILES_MATCHING
# PATTERN *.h *.hpp *.inl) 对齐; 编译期头文件由 include_directories('.') 解析, 不依赖本清单.
# Meson 不支持 glob, 新增/删除头文件时需同步这里, 装到 <includedir>/quant1x/<原目录结构>.
quant1x_headers = files(
  'quant1x/app.h',
  'quant1x/backtest/backtest.h',
  'quant1x/backtest/order.h',
  'quant1x/backtest/position.h',
  'quant1x/backtest/stats.h',
  'quant1x/backtest/trade.h',
  'quant1x/base/affinity.h',
  'quant1x/base/algo.h',
  'quant1x/base/api.h',
  'quant1x/base/argparser/complete.hpp',
  'quant1x/base/argparser/error.hpp',
  'quant1x/base/argparser/help.hpp',
  'quant1x/base/argparser/parser.hpp',
  'quant1x/base/argparser/spec.hpp',
  'quant1x/base/atomic.h',
  'quant1x/base/bits.h',
  'quant1x/base/buffer.h',
  'quant1x/base/common.h',
  'quant1x/base/cpu_info.h',
  'quant1x/base/except.h',
  'quant1x/base/feature_detection.h',
  'quant1x/base/filesystem.h',
  'quant1x/base/format.h',
  'quant1x/base/globmatch.hpp',
  'quant1x/base/mmap.h',
  'quant1x/base/numeric.h',
  'quant1x/base/object.h',
  'quant1x/base/safe.h',
  'quant1x/base/simd.h',
  'quant1x/base/strings.h',
  'quant1x/base/time.h',
  'quant1x/base/util.h',
  'quant1x/cache.h',
  'quant1x/command.h',
  'quant1x/config/base.h',
  'quant1x/config/cache.h',
  'quant1x/config/config.h',
  'quant1x/config/data_cache.h',
  'quant1x/config/price_cage.h',
  'quant1x/config/rule_parameter.h',
  'quant1x/config/strategy_parameter.h',
  'quant1x/config/trader_parameter.h',
  'quant1x/config/trading_session.h',
  'quant1x/contrib/data/tdx/bar.h',
  'quant1x/contrib/data/tdx/bar_minute.h',
  'quant1x/contrib/data/tdx/bar_raw.h',
  'quant1x/contrib/data/tdx/chips.h',
  'quant1x/contrib/data/tdx/client.h',
  'quant1x/contrib/data/tdx/config.h',
  'quant1x/contrib/data/tdx/datasource.h',
  'quant1x/contrib/data/tdx/helpers.h',
  'quant1x/contrib/data/tdx/instruments.h',
  'quant1x/contrib/data/tdx/level1/ext/company_category.h',
  'quant1x/contrib/data/tdx/level1/ext/company_content.h',
  'quant1x/contrib/data/tdx/level1/ext/ext_sync.h',
  'quant1x/contrib/data/tdx/level1/ext/instrument_bars.h',
  'quant1x/contrib/data/tdx/level1/std/block.h',
  'quant1x/contrib/data/tdx/level1/std/block_meta.h',
  'quant1x/contrib/data/tdx/level1/std/finance_info.h',
  'quant1x/contrib/data/tdx/level1/std/heartbeat.h',
  'quant1x/contrib/data/tdx/level1/std/hello.h',
  'quant1x/contrib/data/tdx/level1/std/minute_time.h',
  'quant1x/contrib/data/tdx/level1/std/security_bars.h',
  'quant1x/contrib/data/tdx/level1/std/security_count.h',
  'quant1x/contrib/data/tdx/level1/std/security_list.h',
  'quant1x/contrib/data/tdx/level1/std/security_list_old.h',
  'quant1x/contrib/data/tdx/level1/std/security_quote.h',
  'quant1x/contrib/data/tdx/level1/std/transaction.h',
  'quant1x/contrib/data/tdx/level1/std/xdxr_info.h',
  'quant1x/contrib/data/tdx/minute.h',
  'quant1x/contrib/data/tdx/protocol.h',
  'quant1x/contrib/data/tdx/sector.h',
  'quant1x/contrib/data/tdx/trans.h',
  'quant1x/contrib/data/tdx/xdxr.h',
  'quant1x/core/base.h',
  'quant1x/core/decode.h',
  'quant1x/core/defaults.h',
  'quant1x/core/lazy.h',
  'quant1x/data/adapter.h',
  'quant1x/data/base.h',
  'quant1x/data/cache.h',
  'quant1x/data/market.h',
  'quant1x/data/meta/calendar.h',
  'quant1x/data/meta/exchange.h',
  'quant1x/data/meta/instrument.h',
  'quant1x/data/meta/region.h',
  'quant1x/data/meta/session.h',
  'quant1x/data/meta/sina/decoder.h',
  'quant1x/data/meta/ticker_rules/market_bse.h',
  'quant1x/data/meta/ticker_rules/market_hkex.h',
  'quant1x/data/meta/ticker_rules/market_sse.h',
  'quant1x/data/meta/ticker_rules/market_szse.h',
  'quant1x/data/meta/ticker_rules/market_usa.h',
  'quant1x/data/meta/ticker_rules/rule.h',
  'quant1x/data/meta/timestamp.h',
  'quant1x/data/schema/adjustment.h',
  'quant1x/data/schema/bar.h',
  'quant1x/data/schema/company.h',
  'quant1x/data/schema/dividend.h',
  'quant1x/data/schema/sector.h',
  'quant1x/data/schema/trade.h',
  'quant1x/data/status.h',
  'quant1x/data/storage/storage.h',
  'quant1x/distributed/id/crc32.h',
  'quant1x/distributed/id/error.h',
  'quant1x/distributed/id/generator.h',
  'quant1x/distributed/id/hlc.h',
  'quant1x/distributed/id/id.h',
  'quant1x/distributed/id/queue.h',
  'quant1x/distributed/id/state_store.h',
  'quant1x/encoding/charsets.h',
  'quant1x/encoding/csv.h',
  'quant1x/encoding/json.h',
  'quant1x/encoding/yaml.h',
  'quant1x/engine/rule_context.h',
  'quant1x/engine/rule_engine.h',
  'quant1x/engine/rule_error.h',
  'quant1x/engine/strategy.h',
  'quant1x/factors/base_compat.h',
  'quant1x/factors/f10.h',
  'quant1x/factors/factory.h',
  'quant1x/factors/financial_report.h',
  'quant1x/factors/history.h',
  'quant1x/factors/notice.h',
  'quant1x/factors/safety_score.h',
  'quant1x/factors/share_holder.h',
  'quant1x/formula.h',
  'quant1x/formula/formula.h',
  'quant1x/indicators/cdtd.h',
  'quant1x/indicators/f89k.h',
  'quant1x/indicators/hjk.h',
  'quant1x/indicators/ma1x.h',
  'quant1x/indicators/p2fb.h',
  'quant1x/indicators/support.h',
  'quant1x/io/base.h',
  'quant1x/io/connection_pool.h',
  'quant1x/io/csv-reader.h',
  'quant1x/io/csv-writer.h',
  'quant1x/io/endpoint.h',
  'quant1x/io/http.h',
  'quant1x/io/operation_handler.h',
  'quant1x/learn/fpgrowth/fp_growth.h',
  'quant1x/learn/fpgrowth/fp_growth_core.h',
  'quant1x/log/lazy_daily_sink.h',
  'quant1x/log/logger.h',
  'quant1x/log/router_sink.h',
  'quant1x/num/align.h',
  'quant1x/num/decimals.h',
  'quant1x/num/dtype.h',
  'quant1x/num/elementwise.h',
  'quant1x/num/ewm.h',
  'quant1x/num/fillna.h',
  'quant1x/num/logic.h',
  'quant1x/num/matrix.h',
  'quant1x/num/ndarray.h',
  'quant1x/num/num.h',
  'quant1x/num/reduce.h',
  'quant1x/num/regression.h',
  'quant1x/num/rolling.h',
  'quant1x/num/shift.h',
  'quant1x/num/window.h',
  'quant1x/pandas/dataframe.h',
  'quant1x/pandas/ewm.h',
  'quant1x/pandas/periods.h',
  'quant1x/pandas/rule.h',
  'quant1x/pandas/series.h',
  'quant1x/plugins/plugin_api.h',
  'quant1x/plugins/plugin_loader.h',
  'quant1x/proto/chips.pb.h',
  'quant1x/proto/data.h',
  'quant1x/proto/snapshot.capnp.h',
  'quant1x/proto/trans.pb.h',
  'quant1x/proto/xdxr.pb.h',
  'quant1x/realtime/snapshot.h',
  'quant1x/resources/meta/blocks.h',
  'quant1x/runtime/cache1d.h',
  'quant1x/runtime/core.h',
  'quant1x/runtime/crash.h',
  'quant1x/runtime/once.h',
  'quant1x/runtime/ringbuffer.h',
  'quant1x/runtime/scheduler.h',
  'quant1x/runtime/service.h',
  'quant1x/ta/boll.h',
  'quant1x/ta/ema.h',
  'quant1x/ta/ma.h',
  'quant1x/ta/macd.h',
  'quant1x/ta/rolling.h',
  'quant1x/ta/rolling_window.h',
  'quant1x/ta/rsi.h',
  'quant1x/ta/sma.h',
  'quant1x/ta/ta.h',
  'quant1x/ta/trend.h',
  'quant1x/ta/type_default.h',
  'quant1x/ta/waves.h',
  'quant1x/test/test.h',
  'quant1x/trader/account.h',
  'quant1x/trader/constants.h',
  'quant1x/trader/fee.h',
  'quant1x/trader/holding.h',
  'quant1x/trader/order.h',
  'quant1x/trader/order_cache.h',
  'quant1x/trader/order_state.h',
  'quant1x/trader/position.h',
  'quant1x/trader/tracker.h',
  'quant1x/trader/trader.h',
)

install_headers(quant1x_headers, preserve_path: true)

git = find_program('git', required: false)
git_hash = ''
git_tag = ''
if git.found()
  git_hash = run_command(git, 'rev-parse', '--short', 'HEAD', check: false).stdout().strip()
  git_tag = run_command(git, 'describe', '--tags', '--abbrev=0', check: false).stdout().strip()
endif

# 版本号的唯一来源是 project() 读到的 git tag, 这里只做拆分:
# 先按 '-' 截掉预发布后缀, 再按 '.' 切分; 缺位补 '0', 无 tag 时整段退化为 0.0.0
_parts = meson.project_version() == '' ? [] : meson.project_version().split('-')[0].split('.')
conf = configuration_data()
conf.set('PROJECT_VERSION', meson.project_version())
conf.set('PROJECT_VERSION_MAJOR', _parts.length() > 0 ? _parts[0] : '0')
conf.set('PROJECT_VERSION_MINOR', _parts.length() > 1 ? _parts[1] : '0')
conf.set('PROJECT_VERSION_PATCH', _parts.length() > 2 ? _parts[2] : '0')
conf.set('TAG_COMMIT_HASH', git_hash)
conf.set('LATEST_TAG', git_tag)
conf.set('GIT_AUTHOR_NAME', '')
conf.set('GIT_AUTHOR_EMAIL', '')
conf.set('GIT_AUTHOR_DATE', '')
foreach flag : ['SUPPORTS_C11', 'SUPPORTS_C17', 'SUPPORTS_CXX17', 'SUPPORTS_CXX20']
  conf.set(flag, '1')
endforeach
conf.set('CMAKE_HOST_SYSTEM_NAME', host_machine.system())
conf.set('CMAKE_SYSTEM', host_machine.system())
conf.set('CMAKE_SYSTEM_PROCESSOR', host_machine.cpu())
conf.set('BUILD_TYPE', get_option('buildtype'))
conf.set('TARGET_COMPILE_OPTIONS', ' '.join(cpp_args))
conf.set('C_STANDARD', '11')
conf.set('C_STANDARD_REQUIRED', 'ON')
conf.set('C_EXTENSIONS', 'ON')
conf.set('C_FLAGS', '')
conf.set('C_FLAGS_DEBUG', '')
conf.set('C_FLAGS_RELEASE', '')
conf.set('CXX_STANDARD', '20')
conf.set('CXX_STANDARD_REQUIRED', 'ON')
conf.set('CXX_EXTENSIONS', 'OFF')
conf.set('CXX_FLAGS', '')
conf.set('CXX_FLAGS_DEBUG', '')
conf.set('CXX_FLAGS_RELEASE', '')
conf.set('C_COMPILER_ID', '')
conf.set('C_COMPILER_VERSION', '')
conf.set('C_COMPILER_PATH', '')
conf.set('CXX_COMPILER_ID', cpp.get_id())
conf.set('CXX_COMPILER_VERSION', cpp.version())
conf.set('CXX_COMPILER_PATH', '')
conf.set('CUDA_FLAGS_DEBUG', 'N/A')
conf.set('CUDA_FLAGS_RELEASE', 'N/A')
conf.set('CMAKE_EXE_LINKER_FLAGS_DEBUG', '')
conf.set('CMAKE_EXE_LINKER_FLAGS_RELEASE', '')
foreach dep_name : [
  'DEPENDENCY_OPENSSL', 'DEPENDENCY_ASIO', 'DEPENDENCY_ICONV', 'DEPENDENCY_FMT',
  'DEPENDENCY_ZLIB', 'DEPENDENCY_XSIMD', 'DEPENDENCY_BSHOSHANY_THREAD_POOL',
  'DEPENDENCY_CRONCPP', 'DEPENDENCY_TSL_ROBIN_MAP', 'DEPENDENCY_ARGPARSE',
  'DEPENDENCY_YAML_CPP', 'DEPENDENCY_PROTOBUF', 'DEPENDENCY_CAPNP',
  'DEPENDENCY_MIMALLOC', 'DEPENDENCY_SPDLOG', 'DEPENDENCY_CPR',
  'DEPENDENCY_BENCHMARK', 'DEPENDENCY_CATCH2',
]
  conf.set(dep_name, '')
endforeach
conf.set('HAVE_MIMALLOC', '0')
conf.set('MIMALLOC_MODE', '')

configure_file(
  input: 'quant1x/build-info.h.in',
  output: 'build-info.h',
  configuration: conf)

q1x = executable('q1x', 'main.cpp',
  include_directories: [inc, include_directories('.')],
  dependencies: [quant1x_dep],
  cpp_args: cpp_args,
  install: true)

# ==============================
# 测试
# 与 tests/CMakeLists.txt 同一套分组：Catch2 用例按模块合并成 4 个可执行，
# 自带 main 的测试程序与 gtest 各自独立；全部 build_by_default: false，
# `meson compile` 不构建，`meson test` 按需构建并运行。
# ==============================
catch2_dep = dependency('catch2-with-main', method: 'pkg-config')
gtest_dep = dependency('gtest_main', method: 'pkg-config')

catch2_groups = {
  'num': [
    'tests/tdd-formula.cpp',
    'tests/tdd-num-ndarray.cpp',
    'tests/tdd-rolling.cpp',
    'tests/tdd-series.cpp',
    'tests/tdd-ta-ma.cpp',
    'tests/tdd-ta-dbscan.cpp',
    'tests/tdd-linear-regression.cpp',
    'tests/tdd-number-range.cpp',
    'tests/tdd-peaks.cpp',
    'tests/tdd-waves.cpp',
    'tests/tdd-patterns-wave-release.cpp',
    'tests/tdd-std-util.cpp',
    'tests/tdd-globmatch.cpp',
    'tests/tdd-dataframe-ewm.cpp',
    'tests/tdd-dataframe-data.cpp',
    'tests/tdd-dataframe-release.cpp',
  ],
  'data': [
    'tests/tdd-bars.cpp',
    'tests/tdd-datasets.cpp',
    'tests/tdd-chips.cpp',
    'tests/tdd-xdxr.cpp',
    'tests/tdd-snapshot.cpp',
    'tests/tdd-encoding-csv.cpp',
    'tests/tdd-encoding-json.cpp',
    'tests/tdd-json.cpp',
    'tests/tdd-yaml-deserialize.cpp',
    'tests/tdd-yaml-deserialize-config.cpp',
    'tests/tdd-charsets.cpp',
    'tests/tdd-iconv.cpp',
    'tests/tdd-level1.cpp',
    'tests/tdd-level1-detect-server.cpp',
    'tests/tdd-level1-encoding.cpp',
    'tests/tdd-calendar.cpp',
    'tests/test-calender.cpp',
    'tests/tdd-timestamp.cpp',
    'tests/tdd-times.cpp',
  ],
  'runtime': [
    'tests/tdd-error.cpp',
    'tests/tdd-homedir.cpp',
    'tests/tdd-config.cpp',
    'tests/tdd-strings.cpp',
    'tests/tdd-all.cpp',
    'tests/tdd-session.cpp',
    'tests/tdd-touch.cpp',
    'tests/tdd-filelock.cpp',
    'tests/tdd-logger.cpp',
    'tests/tdd-logger-dist.cpp',
    'tests/tdd-lazy-log.cpp',
    'tests/tdd-http.cpp',
    'tests/tdd-asio.cpp',
    'tests/tdd-cron.cpp',
    'tests/tdd-distributed-id.cpp',
  ],
  'contrib': [
    'tests/tdd-f10-notices.cpp',
    'tests/tdd-f10-safety-score.cpp',
    'tests/tdd-f10-margin-trading.cpp',
    'tests/tdd-f10-capital.cpp',
    'tests/tdd-backtest-roundtrip.cpp',
    'tests/tdd-backtest-roundtrip-extra.cpp',
    'tests/tdd-backtest-result-compat.cpp',
    'tests/tdd-backtest-order.cpp',
    'tests/tdd-strategies.cpp',
    'tests/tdd-trader-order.cpp',
    'tests/tdd-trader-price.cpp',
    'tests/tdd-history.cpp',
  ],
}

foreach group_name, sources : catch2_groups
  test_exe = executable('catch2-' + group_name, sources,
    include_directories: inc,
    dependencies: [quant1x_dep, catch2_dep],
    cpp_args: cpp_args,
    build_by_default: false)
  test('catch2-' + group_name, test_exe,
    workdir: meson.project_source_root(),
    timeout: 60)
endforeach

app_tests = {
  'app-test-crash': 'tests/test-crash.cpp',
  'app-test-ringbuffer': 'tests/test-ringbuffer.cpp',
  'app-test-highest_one_bit': 'tests/test-highest_one_bit.cpp',
  'app-test-argparser-parser': 'tests/test-argparser-parser.cpp',
  'app-test-argparser-complete': 'tests/test-argparser-complete.cpp',
  'app-tdd-num-parity': 'tests/tdd-num-parity.cpp',
  'app-tdd-formula-parity': 'tests/tdd-formula-parity.cpp',
  'app-tdd-indicators': 'tests/tdd-indicators.cpp',
  'app-tdd-backtest-ashare': 'tests/tdd-backtest-ashare.cpp',
  'app-tdd-backtest-release': 'tests/tdd-backtest-release.cpp',
  'app-test_fp_growth': 'tests/test_fp_growth.cpp',
  'app-debug_snake_case': 'tests/debug_snake_case.cpp',
  'app-mmap-read': 'tests/mmap-read.cpp',
  'app-mmap-write': 'tests/mmap-write.cpp',
  'app-test-iconv': 'tests/test-iconv.cpp',
  'app-test-multibar': 'tests/test-multibar.cpp',
  'app-test_go_strings_port': 'tests/test_go_strings_port.cpp',
}

if host_machine.system() == 'windows'
  app_tests += {'app-crash-windows': 'tests/crash-windows.cpp'}
else
  app_tests += {'app-crash-linux': 'tests/crash-linux.cpp'}
endif

foreach app_name, source : app_tests
  test_exe = executable(app_name, source,
    include_directories: inc,
    dependencies: [quant1x_dep],
    cpp_args: cpp_args,
    build_by_default: false)
  test(app_name, test_exe,
    workdir: meson.project_source_root(),
    timeout: 60)
endforeach

# gtest-tdd-ta 仍按旧 ta::Series 接口编写（ta/rolling.h 编译失败），待迁移后再启用
gtest_tests = {
  'gtest-test_security_quote_implicit_spread': 'tests/test_security_quote_implicit_spread.cpp',
}

foreach test_name, source : gtest_tests
  test_exe = executable(test_name, source,
    include_directories: inc,
    dependencies: [quant1x_dep, gtest_dep],
    cpp_args: cpp_args,
    build_by_default: false)
  test(test_name, test_exe,
    workdir: meson.project_source_root(),
    timeout: 60)
endforeach
