(defpackage :day4)

(defparameter *input*
  (uiop:read-file-lines "../input/day4.txt"))

(defun can-be-printed (len barcode)
  (dotimes (i len)
    (let ((accum #\?))
      (dotimes (j (length barcode))
        (let ((c (char barcode j)))
          (when (= i (mod j len))
            (if (eql accum #\?)
                (setf accum c)
                (unless (or (eql accum c)
                            (eql c #\?))
                  (return-from can-be-printed nil))))))))
  t)

(defun min-instructions (barcode)
  (let ((len (length barcode)))
    (dotimes (i len)
      (when (can-be-printed (+ i 1) barcode)
        (return-from min-instructions (+ i 1))))))

(defun part1 (input)
  (reduce '+
          (loop for line in input collect
            (min-instructions line))))

(defun part2 (input)
  (part1 (list (format nil "~{~a~}" input))))

(defun run ()
  (format t "Part 1: ~D~%" (part1 *input*))
  (format t "Part 2: ~D~%"(part2 *input*)))
