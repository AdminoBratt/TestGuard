; An assertion call inside a test. parse.rs keeps a match only if @handle is a test handle
; (a *testing.T/B/F or testing.TB parameter, or t, b, f, tb), @testify a testify package or
; object, and @suite a suite test's receiver (names.scm and tests.scm find them).

; t.Error, t.Errorf, t.Fatal, t.Fatalf, t.Fail, t.FailNow on a test handle, also written
; (t).Errorf(...) or testing.TB(t).Errorf(...) (parse.rs checks @conversion is `testing`),
; or on a handle kept in a field named like one: tc.t.Errorf(...), h.tb.Fatal(...).
(call_expression
  function: (selector_expression
    operand: [
        (identifier) @handle
        (parenthesized_expression (identifier) @handle)
        (selector_expression field: (field_identifier) @handle)
        (call_expression
          function: (selector_expression operand: (identifier) @conversion)
          arguments: (argument_list . (identifier) @handle .))
      ]
    field: (field_identifier) @method)
  (#match? @method "^(Error|Errorf|Fatal|Fatalf|Fail|FailNow)$")) @assertion

; Any call on testify's assert or require, or on an object from assert.New(t).
(call_expression
  function: (selector_expression
    operand: (identifier) @testify)) @assertion

; In a suite: s.T().Errorf(...) and friends.
(call_expression
  function: (selector_expression
    operand: (call_expression
      function: (selector_expression
        operand: (identifier) @suite
        field: (field_identifier) @t))
    field: (field_identifier) @method)
  (#eq? @t "T")
  (#match? @method "^(Error|Errorf|Fatal|Fatalf|Fail|FailNow)$")) @assertion

; In a suite: s.Require().Equal(...), s.Assert().True(...).
(call_expression
  function: (selector_expression
    operand: (call_expression
      function: (selector_expression
        operand: (identifier) @suite
        field: (field_identifier) @which)))
  (#match? @which "^(Require|Assert)$")) @assertion

; In a suite: s.Equal(...) and every other testify assertion a suite has (from testify's
; assert/assertion_forward.go; each also has an ...f form).
(call_expression
  function: (selector_expression
    operand: (identifier) @suite
    field: (field_identifier) @method)
  (#match? @method "^(Condition|Contains|DirExists|ElementsMatch|Empty|Equal|EqualError|EqualExportedValues|EqualValues|Error|ErrorAs|ErrorContains|ErrorIs|Eventually|EventuallyWithT|Exactly|Fail|FailNow|False|FileExists|Greater|GreaterOrEqual|HTTPBodyContains|HTTPBodyNotContains|HTTPError|HTTPRedirect|HTTPStatusCode|HTTPSuccess|Implements|InDelta|InDeltaMapValues|InDeltaSlice|InEpsilon|InEpsilonSlice|IsDecreasing|IsIncreasing|IsNonDecreasing|IsNonIncreasing|IsNotType|IsType|JSONEq|Len|Less|LessOrEqual|Negative|Never|Nil|NoDirExists|NoError|NoFileExists|NotContains|NotElementsMatch|NotEmpty|NotEqual|NotEqualValues|NotErrorAs|NotErrorIs|NotImplements|NotNil|NotPanics|NotRegexp|NotSame|NotSubset|NotZero|Panics|PanicsWithError|PanicsWithValue|Positive|Regexp|Same|Subset|True|WithinDuration|WithinRange|YAMLEq|Zero)f?$")) @assertion

; With testify dot-imported (names.scm): bare Equal(t, ...), NoError(t, err) and so on.
(call_expression
  function: (identifier) @dotted
  (#match? @dotted "^(Condition|Contains|DirExists|ElementsMatch|Empty|Equal|EqualError|EqualExportedValues|EqualValues|Error|ErrorAs|ErrorContains|ErrorIs|Eventually|EventuallyWithT|Exactly|Fail|FailNow|False|FileExists|Greater|GreaterOrEqual|HTTPBodyContains|HTTPBodyNotContains|HTTPError|HTTPRedirect|HTTPStatusCode|HTTPSuccess|Implements|InDelta|InDeltaMapValues|InDeltaSlice|InEpsilon|InEpsilonSlice|IsDecreasing|IsIncreasing|IsNonDecreasing|IsNonIncreasing|IsNotType|IsType|JSONEq|Len|Less|LessOrEqual|Negative|Never|Nil|NoDirExists|NoError|NoFileExists|NotContains|NotElementsMatch|NotEmpty|NotEqual|NotEqualValues|NotErrorAs|NotErrorIs|NotImplements|NotNil|NotPanics|NotRegexp|NotSame|NotSubset|NotZero|Panics|PanicsWithError|PanicsWithValue|Positive|Regexp|Same|Subset|True|WithinDuration|WithinRange|YAMLEq|Zero)f?$")) @assertion

; In an Example test, the `// Output:` comment is the check: without it the example only
; compiles and never runs.
((comment) @assertion
  (#match? @assertion "^//[ \t]*(Output|Unordered output):"))
