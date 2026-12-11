# Area 2: the code against the specification

Role: judge. Read `spec/` and `src/`.

Look for:
- a requirement the code doesn't meet, or meets otherwise than written: follow each
  requirement to the code that meets it;
- code that does what no requirement asks (PROC-6): behaviour, a look, a key, a setting, a
  message's words;
- code that meets a requirement but names none, where its neighbours do;
- a text the user sees (a message, a tooltip, a title) worded otherwise than the specification
  gives it.

Proof: the requirement's ID and words, and the file and line that disagree, with what the code
does instead; where it can be shown, a test or the steps in the program that show it.
