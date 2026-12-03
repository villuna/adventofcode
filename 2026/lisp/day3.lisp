(defpackage :day3)

(defparameter *input*
  (uiop:read-file-lines "../input/day3.txt"))

(defstruct coord x y)

(defun coord= (c1 c2)
  (and
   (= (coord-x c1) (coord-x c2))
   (= (coord-y c1) (coord-y c2))))

(defstruct environment map width height)

(defun parse (input)
  (let* ((width (length (car input)))
         (height (length input))
         (map (list)))
    (dotimes (x width)
      (dotimes (y height)
        (let ((c (char (nth y input) x)))
          (if (eql c #\#)
              (pushnew (make-coord :x x :y y) map)))))
    (make-environment :map (reverse map) :width width :height height)))

(defun part1 (env)
  (let ((squares 0))
    (dolist (tree (environment-map env))
      (dolist (other (environment-map env))
        (if (and (= (coord-y tree) (coord-y other))
                 (> (coord-x other) (coord-x tree)))
            (let* ((side-length (- (coord-x other) (coord-x tree)))
                   (bottom-left (make-coord
                                  :x (coord-x tree)
                                  :y (+ side-length (coord-y tree))))
                   (bottom-right (make-coord
                                  :x (coord-x other)
                                  :y (+ side-length (coord-y other)))))
              (if (and (member bottom-left (environment-map env) :test 'coord=)
                       (member bottom-right (environment-map env) :test 'coord=))
                  (setf squares (+ squares 1)))))))
    squares))

(defun part2 (env)
  (let ((squares 0))
    (dolist (tree (environment-map env))
      (dolist (other (environment-map env))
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
            (if (and (member t1a (environment-map env) :test 'coord=)
                    (member t1b (environment-map env) :test 'coord=))
                (setf squares (+ squares 1)))
            (if (and (member t2a (environment-map env) :test 'coord=)
                    (member t2b (environment-map env) :test 'coord=))
                (setf squares (+ squares 1)))))))
    (/ squares 8)))


(part1 (parse *input*))
(part2 (parse *input*))

(defparameter *test*
'("#######"
  "#######"
  "#######"
  "#######"
  "#######"
  "#######"
  "#######"))

(part2 (parse *test*))
