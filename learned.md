# Learned

## Character classes
- Character classes can be written with backslash followed by a letter like \d or \w

- The \d check if the given input has number between 0 - 9
- The \w character class matches any alphanumeric character (a-z, A-Z, 0-9) and underscore _.

- Positive character groups match any character that appears within a pair of square brackets ([]).
 -- Example  
    [abc] matches "apple" because it contains a.
    [abc] matches "cab" because it contains a, b, and c.
    [abc] does not match "dog" because it contains neither a, b, nor c.
    [123] matches "a1b2c3" because it contains 1, 2, and 3.


- Negative character groups are the inverse of positive character groups. They match any character that is not present inside the square brackets ([]).

A negative character group is created by placing a caret ^ immediately after the opening bracket.

The syntax looks like this: [^characters]

For example:

    [^abc] should match "cat", since t is not in the set a, b, or c.
    [^abc] should not match "cab", since all the characters are in the set.
