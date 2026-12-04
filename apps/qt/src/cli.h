// The command line of `apps/shared/cli.rs`: `--scenario app|list` (app by default) and
// `--rows N` (100 by default), each also as `--option=value`. Bad arguments exit with status 2.

#pragma once

#include <optional>
#include <string>
#include <vector>

namespace cli {

enum class Kind { App, List };

struct Scenario {
    Kind kind = Kind::App;
    unsigned long long count = 100;

    const char *title() const { return kind == Kind::App ? "gui-bench app" : "gui-bench list"; }
};

/// Reads the scenario from the arguments after the program name, or gives the error text.
std::optional<Scenario> parse(const std::vector<std::string> &args, std::string *error);

/// Parses the process arguments, and exits with status 2 and the usage on error.
Scenario fromArgs(const char *name, int argc, char **argv);

} // namespace cli
