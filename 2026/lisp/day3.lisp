(defpackage :day3)

(defparameter *input*
  (uiop:read-file-lines "../input/day3.txt"))

(defstruct coord x y)

(defun coord= (c1 c2)
  (and
   (= (coord-x c1) (coord-x c2))
   (= (coord-y c1) (coord-y c2))))

(defstruct environment map width height)

(defun env-id (coord env)
  (+ (* (coord-y coord) (environment-width env)) (coord-x coord)))

(defun env-add (coord env)
  (setf (gethash (env-id coord env) (environment-map env)) coord))

(defun env-in-bounds (coord env)
  (let ((x (coord-x coord))
        (y (coord-y coord))
        (width (environment-width env))
        (height (environment-height env)))
    (and (>= x 0)
         (< x width)
         (>= y 0)
         (< y height))))

(defun env-contains (coord env)
  (if (env-in-bounds coord env)
      (gethash (env-id coord env) (environment-map env))
      nil))

(defmacro env-iter (var1 env body)
  `(loop for ,var1 being the hash-value of (environment-map ,env) do ,body))

(defun parse (input)
  (let* ((width (length (car input)))
         (height (length input))
         (env (make-environment :map (make-hash-table) :width width :height height)))
    (dotimes (x width)
      (dotimes (y height)
        (let ((c (char (nth y input) x)))
          (if (eql c #\#)
              (env-add (make-coord :x x :y y) env)))))
    env))

(defun part1 (env)
  (let ((squares 0))
    (env-iter tree env
      (env-iter other env
        (if (and (= (coord-y tree) (coord-y other))
                 (> (coord-x other) (coord-x tree)))
            (let* ((side-length (- (coord-x other) (coord-x tree)))
                   (bottom-left (make-coord
                                  :x (coord-x tree)
                                  :y (+ side-length (coord-y tree))))
                   (bottom-right (make-coord
                                  :x (coord-x other)
                                  :y (+ side-length (coord-y other)))))
              (if (and (env-contains bottom-left env)
                       (env-contains bottom-right env))
                  (setf squares (+ squares 1)))))))
    squares))

(defun part2 (env)
  (let ((squares 0))
    (env-iter tree env
      (env-iter other env
        (unless (coord= tree other)
          (let* ((dx (- (coord-x other) (coord-x tree)))
                 (dy (- (coord-y other) (coord-y tree)))
                 (t1a (make-coord
                       :x (- (coord-x tree) dy)
                       :y (+ (coord-y tree) dx)))
                 (t1b (make-coord
                       :x (- (coord-x other) dy)
                       :y (+ (coord-y other) dx)))
                 (t2a (make-coord
                       :x (+ (coord-x tree) dy)
                       :y (- (coord-y tree) dx)))
                 (t2b (make-coord
                       :x (+ (coord-x other) dy)
                       :y (- (coord-y other) dx))))
            (if (and (env-contains t1a env)
                     (env-contains t1b env))
                (setf squares (+ squares 1)))
            (if (and (env-contains t2a env)
                     (env-contains t2b env))
                (setf squares (+ squares 1)))))))
    (/ squares 8)))

(defun run ()
  (let ((env (parse *input*)))
    (format t "Part 1: ~D~%" (part1 env))
    (format t "Part 2: ~D~%" (part2 env))))
