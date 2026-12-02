(defpackage :day2)

(defparameter *input*
  (string-trim '(#\Newline) (uiop:read-file-string "../input/day2.txt")))

(defparameter *positions*
  '((#\r . 0)
    (#\o . 1)
    (#\y . 2)
    (#\g . 3)
    (#\b . 4)
    (#\v . 5)))

(defun part1 ()
  (let ((parsed (loop for char across *input*
                      collect (cdr (assoc char *positions*))))
        (pos 0)
        (travelled 0))
    (loop for next in parsed do
      (let* ((dist (mod (- next pos) 6))
             (dist (if (= dist 0) 6 dist)))
        (setf travelled (+ travelled dist))
        (setf pos next)))
    travelled))

(defun input-cmp-val (c)
  (let ((val (cdr (assoc c *positions*))))
    (if (= val 0) 6 val)))

(defun rearrange-input (input)
  (sort (copy-seq input) (lambda (x y) (> (input-cmp-val x) (input-cmp-val y)))))

(defun part2 ()
  (let ((*input* (rearrange-input *input*)))
    (part1)))

(part1)
(part2)
