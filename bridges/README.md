# 提供 各种平台的livephoto/动态照片 到 .livephoto 文件的互转
# 预期的是，这里只是一个包装层，核心代码仍旧使用rust编写，降低重复实现 struct/parse/write 的维护成本，各平台的包只保留平台特定代码，虽然我知道会引入ffi等，提升复杂度，但是比起重复实现 format/parse/write所带来的兼容问题，我认为是值得的