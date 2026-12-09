;; Stamp slides: a SlideCraft plugin written in WebAssembly text (no toolchain needed; SlideCraft
;; compiles it when the plugin is imported). It puts a stamp on every slide by running commands:
;; slide.go to each slide in turn (until there is no next one), insert.textBox (bottom left), text.exit, then the
;; stamp's look (format.size, format.bold, format.color), its layer name (shape.rename) and a white box
;; behind it (shape.fill).
;; The run is one undo step.
;;
;; Memory: the input JSON at 0 (at most 32 KiB), fixed strings from 40000, the JSON being built
;; for a command at 50000, a command's reply at 56000.
(module
  (import "slidecraft" "call" (func $call (param i32 i32 i32 i32) (result i32)))
  (import "slidecraft" "reply_len" (func $reply_len (result i32)))
  (import "slidecraft" "reply_read" (func $reply_read (param i32 i32) (result i32)))
  (import "slidecraft" "log" (func $log (param i32 i32)))
  (import "slidecraft" "notify" (func $notify (param i32 i32)))
  (import "slidecraft" "set_output" (func $set_output (param i32 i32)))
  (memory (export "memory") 1)

  ;; Command ids.
  (data (i32.const 40000) "slide.go")              ;; 8
  (data (i32.const 40010) "insert.textBox")        ;; 14
  (data (i32.const 40030) "text.exit")             ;; 9
  (data (i32.const 40040) "format.size")           ;; 11
  (data (i32.const 40060) "format.bold")           ;; 11
  (data (i32.const 40080) "format.color")          ;; 12
  (data (i32.const 40100) "shape.rename")          ;; 12
  (data (i32.const 40120) "shape.fill")            ;; 10
  ;; JSON pieces.
  (data (i32.const 40200) "{\"index\":")           ;; 9
  (data (i32.const 40220) "}")                     ;; 1
  (data (i32.const 40230) "{\"rect\":[24,494,240,36],\"text\":\"") ;; 32
  (data (i32.const 40270) "\"}")                   ;; 2
  (data (i32.const 40280) "{}")                    ;; 2
  (data (i32.const 40290) "{\"size\":20}")         ;; 11
  (data (i32.const 40310) "{\"on\":true}")         ;; 11
  (data (i32.const 40330) "{\"color\":\"#C0392B\"}") ;; 19
  (data (i32.const 40360) "{\"name\":\"Stamp\"}")  ;; 16
  (data (i32.const 40380) "{\"stamped\":")         ;; 11
  ;; The stamps, as they appear in the input (quoted) and as written.
  (data (i32.const 40400) "\"CONFIDENTIAL\"")      ;; 14
  (data (i32.const 40420) "\"FOR REVIEW\"")        ;; 12
  (data (i32.const 40440) "DRAFT")                 ;; 5
  ;; Messages.
  (data (i32.const 40500) "The input is larger than 32 KiB") ;; 31
  (data (i32.const 40540) "Stamped a slide")       ;; 15
  (data (i32.const 40560) "Stamped every slide")   ;; 19

  (global $input_len (mut i32) (i32.const 0))
  (global $out (mut i32) (i32.const 50000))

  ;; Whether the input holds the `len` bytes at `needle`.
  (func $contains (param $needle i32) (param $len i32) (result i32)
    (local $at i32) (local $k i32)
    (block $no
      (loop $scan
        (br_if $no (i32.gt_s (i32.add (local.get $at) (local.get $len)) (global.get $input_len)))
        (local.set $k (i32.const 0))
        (block $differ
          (loop $cmp
            (if (i32.ge_u (local.get $k) (local.get $len)) (then (return (i32.const 1))))
            (br_if $differ
              (i32.ne (i32.load8_u (i32.add (local.get $at) (local.get $k)))
                      (i32.load8_u (i32.add (local.get $needle) (local.get $k)))))
            (local.set $k (i32.add (local.get $k) (i32.const 1)))
            (br $cmp)))
        (local.set $at (i32.add (local.get $at) (i32.const 1)))
        (br $scan)))
    (i32.const 0))

  ;; Start building a command's JSON; append bytes; append a number; the length built.
  (func $start (global.set $out (i32.const 50000)))
  (func $put (param $ptr i32) (param $len i32)
    (memory.copy (global.get $out) (local.get $ptr) (local.get $len))
    (global.set $out (i32.add (global.get $out) (local.get $len))))
  (func $put_num (param $n i32)
    (local $digits i32) (local $tmp i32) (local $i i32)
    (if (i32.eqz (local.get $n)) (then (call $put (i32.const 40590) (i32.const 1)) (return)))
    ;; Digits backwards into 49900.., then forwards into the output.
    (local.set $tmp (local.get $n))
    (block $done
      (loop $d
        (br_if $done (i32.eqz (local.get $tmp)))
        (i32.store8 (i32.add (i32.const 49900) (local.get $digits))
                    (i32.add (i32.const 48) (i32.rem_u (local.get $tmp) (i32.const 10))))
        (local.set $tmp (i32.div_u (local.get $tmp) (i32.const 10)))
        (local.set $digits (i32.add (local.get $digits) (i32.const 1)))
        (br $d)))
    (local.set $i (local.get $digits))
    (block $copied
      (loop $c
        (br_if $copied (i32.eqz (local.get $i)))
        (local.set $i (i32.sub (local.get $i) (i32.const 1)))
        (i32.store8 (global.get $out) (i32.load8_u (i32.add (i32.const 49900) (local.get $i))))
        (global.set $out (i32.add (global.get $out) (i32.const 1)))
        (br $c))))
  (func $built (result i32) (i32.sub (global.get $out) (i32.const 50000)))
  (data (i32.const 40590) "0")
  ;; A white box, so the stamp reads on any slide (over a picture too).
  (data (i32.const 40610) "{\"color\":\"#FFFFFF\"}") ;; 19

  ;; Run command `id` with the JSON built; on failure, make its message the run's output.
  (func $run (param $id i32) (param $id_len i32) (result i32)
    (local $status i32)
    (local.set $status (call $call (local.get $id) (local.get $id_len) (i32.const 50000) (call $built)))
    (if (local.get $status)
      (then (call $set_output (i32.const 56000) (call $reply_read (i32.const 56000) (i32.const 8000)))))
    (local.get $status))
  ;; Run command `id` with fixed JSON.
  (func $run_with (param $id i32) (param $id_len i32) (param $json i32) (param $json_len i32) (result i32)
    (call $start)
    (call $put (local.get $json) (local.get $json_len))
    (call $run (local.get $id) (local.get $id_len)))

  (func (export "slidecraft_run") (param $len i32) (result i32)
    (local $label i32) (local $label_len i32) (local $slide i32)
    (if (i32.gt_u (local.get $len) (i32.const 32768))
      (then (call $set_output (i32.const 40500) (i32.const 31)) (return (i32.const 1))))
    (global.set $input_len (call $reply_read (i32.const 0) (local.get $len)))
    ;; The stamp the user picked (`params.label`); DRAFT unless another option is named.
    (local.set $label (i32.const 40440))
    (local.set $label_len (i32.const 5))
    (if (call $contains (i32.const 40400) (i32.const 14))
      (then (local.set $label (i32.const 40401)) (local.set $label_len (i32.const 12))))
    (if (call $contains (i32.const 40420) (i32.const 12))
      (then (local.set $label (i32.const 40421)) (local.set $label_len (i32.const 10))))
    (block $no_more
      (loop $each
        ;; slide.go {"index": n}: refused past the last slide.
        (call $start)
        (call $put (i32.const 40200) (i32.const 9))
        (call $put_num (local.get $slide))
        (call $put (i32.const 40220) (i32.const 1))
        (br_if $no_more (call $call (i32.const 40000) (i32.const 8) (i32.const 50000) (call $built)))
        ;; insert.textBox {"rect": […], "text": "<stamp>"}
        (call $start)
        (call $put (i32.const 40230) (i32.const 32))
        (call $put (local.get $label) (local.get $label_len))
        (call $put (i32.const 40270) (i32.const 2))
        (if (call $run (i32.const 40010) (i32.const 14)) (then (return (i32.const 1))))
        (if (call $run_with (i32.const 40030) (i32.const 9) (i32.const 40280) (i32.const 2)) (then (return (i32.const 1))))
        (if (call $run_with (i32.const 40040) (i32.const 11) (i32.const 40290) (i32.const 11)) (then (return (i32.const 1))))
        (if (call $run_with (i32.const 40060) (i32.const 11) (i32.const 40310) (i32.const 11)) (then (return (i32.const 1))))
        (if (call $run_with (i32.const 40080) (i32.const 12) (i32.const 40330) (i32.const 19)) (then (return (i32.const 1))))
        (if (call $run_with (i32.const 40100) (i32.const 12) (i32.const 40360) (i32.const 16)) (then (return (i32.const 1))))
        (if (call $run_with (i32.const 40120) (i32.const 10) (i32.const 40610) (i32.const 19)) (then (return (i32.const 1))))
        (call $log (i32.const 40540) (i32.const 15))
        (local.set $slide (i32.add (local.get $slide) (i32.const 1)))
        (br $each)))
    ;; Back to the first slide, and the result: {"stamped": n}.
    (call $start)
    (call $put (i32.const 40200) (i32.const 9))
    (call $put_num (i32.const 0))
    (call $put (i32.const 40220) (i32.const 1))
    (drop (call $call (i32.const 40000) (i32.const 8) (i32.const 50000) (call $built)))
    (call $start)
    (call $put (i32.const 40380) (i32.const 11))
    (call $put_num (local.get $slide))
    (call $put (i32.const 40220) (i32.const 1))
    (call $set_output (i32.const 50000) (call $built))
    (call $notify (i32.const 40560) (i32.const 19))
    (i32.const 0)))
