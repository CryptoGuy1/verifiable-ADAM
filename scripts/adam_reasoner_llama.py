#!/usr/bin/env python3
"""llama.cpp entry point; shares the weighted ADAM prompt and seven-field schema."""
import sys
from adam_reasoner import main

try:
    main(runtime="llama")
except Exception as error:
    print(str(error), file=sys.stderr)
    sys.exit(1)
