(defpackage :day1)

(defparameter *input*
  (mapcar #'parse-integer (uiop:read-file-lines "../input/day1.txt")))

(defmacro update-value (key function list)
  `(setf (cdr (assoc ,key ,list)) (,function (cdr (assoc ,key ,list)))))

(defmacro increment-or-insert (key list)
  `(if (null (assoc ,key ,list))
       (push (cons ,key 1) ,list)
       (update-value ,key (lambda (x) (+ x 1)) ,list)))

(defun rank-ids (input)
  (let ((cache (list)))
    (dolist (x input)
      (increment-or-insert x cache))
    (mapcar #'car (sort cache #'> :key #'cdr))))


(defun part1 ()
  (let ((ranked (rank-ids *input*)))
    (* (first ranked) (second ranked) (third ranked))))

(defun part2 ()
  (let ((ranked (reverse (rank-ids *input*))))
    (* (first ranked) (second ranked) (third ranked))))

(defun run ()
  (print (part1))
  (print (part2)))

;testing
(defun test ()
  (let ((*input* '(57
                   57
                   55
                   57
                   76
                   78
                   57
                   45
                   43
                   78
                   43
                   76
                   43
                   78
                   57
                   45
                   57
                   76
                   43
                   43
                   76)))
    (run)))
