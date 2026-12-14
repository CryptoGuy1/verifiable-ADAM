#include "json-schema-to-grammar.h"
#include "llama-grammar.h"
#include "unicode.h"
#include "json.h"
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <memory>

static bool matches(const std::string & grammar, const std::string & input) {
    std::unique_ptr<llama_grammar, decltype(&llama_grammar_free_impl)> parsed(
        llama_grammar_init_impl(nullptr, grammar.c_str(), "root", false, nullptr, 0, nullptr, 0),
        llama_grammar_free_impl);
    if (!parsed) throw std::runtime_error("Schema grammar did not compile");
    auto & stacks = llama_grammar_get_stacks(parsed.get());
    for (size_t offset = 0; offset < input.size();) {
        const auto cpt = unicode_cpt_from_utf8(input, offset);
        llama_grammar_accept(parsed.get(), cpt);
        if (stacks.empty()) return false;
    }
    for (const auto & stack : stacks) if (stack.empty()) return true;
    return false;
}
int main(int argc, char ** argv) {
    try {
        if (argc != 3) throw std::runtime_error("Usage: check SCHEMA CASES");
        std::ifstream schema_file(argv[1]), cases_file(argv[2]);
        auto schema = common_json::parse(std::string(std::istreambuf_iterator<char>(schema_file), {}));
        auto cases = common_json::parse(std::string(std::istreambuf_iterator<char>(cases_file), {}));
        const char * flag = std::getenv("VERI_ADAM_COMPACT_JSON");
        bool compact = flag && std::string(flag) == "1";
        auto grammar = json_schema_to_grammar(schema, true);
        int failures = 0;
        for (const auto & row : cases) {
            bool actual = matches(grammar, row.at("text").get<std::string>());
            bool expected = row.at(compact ? "compact" : "default").get<bool>();
            if (actual != expected) {
                std::cerr << "FAIL " << row.at("name").get<std::string>() << ": got " << actual << " expected " << expected << '\n';
                failures++;
            }
        }
        std::cout << (compact ? "compact" : "default") << ": "
                  << cases.size() << " cases, " << failures << " failures\n";
        return failures ? 1 : 0;
    } catch (const std::exception & e) {
        std::cerr << e.what() << '\n'; return 2;
    }
}
