step "assistant descriptions: entries, examples, word search"
PYTHONPATH=python python3 -I tools/check_assistant.py pyrmathczt --self-test
PYTHONPATH=python python3 -I tools/check_assistant.py pyrmathczt
python3 -I python/tests/test_assistant.py
