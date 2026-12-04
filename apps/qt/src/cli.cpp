#include "cli.h"

#include <cstdio>
#include <cstdlib>
#include <limits>

namespace cli {

static const char *const kUsage = "[--scenario app|list] [--rows N]";

/// Parses a whole number the way Rust's `usize::from_str` does: an optional `+`, then digits.
static bool parseCount(const std::string &text, unsigned long long *out)
{
    size_t at = text.size() > 1 && text[0] == '+' ? 1 : 0;
    if (at == text.size())
        return false;
    unsigned long long value = 0;
    for (; at < text.size(); ++at) {
        const char c = text[at];
        if (c < '0' || c > '9')
            return false;
        const unsigned digit = unsigned(c - '0');
        if (value > (std::numeric_limits<unsigned long long>::max() - digit) / 10)
            return false;
        value = value * 10 + digit;
    }
    *out = value;
    return true;
}

std::optional<Scenario> parse(const std::vector<std::string> &args, std::string *error)
{
    std::string scenario = "app";
    unsigned long long count = 100;
    for (size_t i = 0; i < args.size(); ++i) {
        const std::string &argument = args[i];
        const size_t eq = argument.find('=');
        const std::string option = eq == std::string::npos ? argument : argument.substr(0, eq);
        auto value = [&](const char *name, std::string *out) {
            if (eq != std::string::npos) {
                *out = argument.substr(eq + 1);
                return true;
            }
            if (i + 1 < args.size()) {
                *out = args[++i];
                return true;
            }
            *error = std::string(name) + " needs a value";
            return false;
        };
        if (option == "--scenario") {
            if (!value("--scenario", &scenario))
                return std::nullopt;
        } else if (option == "--rows") {
            std::string text;
            if (!value("--rows", &text))
                return std::nullopt;
            if (!parseCount(text, &count)) {
                *error = "--rows takes a whole number, got `" + text + "`";
                return std::nullopt;
            }
        } else {
            *error = "unknown argument `" + argument + "`";
            return std::nullopt;
        }
    }
    if (scenario == "app")
        return Scenario{Kind::App, count};
    if (scenario == "list")
        return Scenario{Kind::List, count};
    *error = "unknown scenario `" + scenario + "`";
    return std::nullopt;
}

Scenario fromArgs(const char *name, int argc, char **argv)
{
    std::vector<std::string> args(argv + 1, argv + argc);
    std::string error;
    const std::optional<Scenario> scenario = parse(args, &error);
    if (!scenario) {
        std::fprintf(stderr, "%s: %s\nusage: %s %s\n", name, error.c_str(), name, kUsage);
        std::exit(2);
    }
    std::fprintf(stderr, "%s: %s { count: %llu }\n", name,
                 scenario->kind == Kind::App ? "App" : "List", scenario->count);
    return *scenario;
}

} // namespace cli
