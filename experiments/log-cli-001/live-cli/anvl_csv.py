"""Private supervised CSV converter. Usage: anvl_csv.py -- INPUT (or - for stdin)."""
import sys

import anvl_log


def main(arguments=None):
    return anvl_log._launch(arguments, development=False, csv=True)


if __name__ == "__main__":
    try:
        code = main()
    except KeyboardInterrupt:
        code = 125
    sys.exit(code)
