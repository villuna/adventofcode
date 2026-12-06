(defpackage :day6)

(ql:quickload :str)
(ql:quickload :queues)
(ql:quickload :queues.simple-queue)

(defparameter *input*
  (uiop:read-file-lines "../input/day6.txt"))

(defun add-connection (light connected table)
  (dolist (other connected)
    (if (gethash light table)
        (push other (gethash light table))
        (setf (gethash light table) (list other)))
    (if (gethash other table)
        (push light (gethash other table))
        (setf (gethash other table) (list light)))))

(defun parse (input)
  (let ((env (make-hash-table)))
    (loop :for line :in input :collect
      (destructuring-bind (light connected)
          (str:split "-" line)
        (let ((l (parse-integer light))
              (c (mapcar 'parse-integer (str:split "," connected))))
        (add-connection l c env))))
    env))

(defun find-corners (env)
  (let ((corners (list)))
    (loop for light being the hash-key of env do
      (when (= 2 (length (gethash light env)))
        (push light corners)))
    corners))

(defun find-corner-pairs (corners env)
  (let ((sidelen (sqrt (hash-table-count env))))
    (dolist (c1 corners)
      (dolist (c2 corners)
        (when (= (length (dijkstra-path env c1 c2)) sidelen)
          (return-from find-corner-pairs
            (values (list c1 c2)
                    (remove-if (lambda (l) (or (= c1 l) (= c2 l))) corners))))))))

(defun dijkstra-path (env start finish)
  (let ((frontier (queues:make-queue :simple-queue))
        (visited (make-hash-table)))
    (queues:qpush frontier (list start))
    (setf (gethash start visited) t)
    (loop
      (let* ((path (queues:qpop frontier))
             (current (first path))
             (connections (gethash current env)))
        (when (equal current finish)
            (return-from dijkstra-path path))
        (dolist (next connections)
          (unless (gethash next visited)
            (setf (gethash next visited) t)
            (let ((nextpath (copy-list path)))
              (push next nextpath)
                (queues:qpush frontier nextpath))))))))

(defun midpoint (lst)
  (nth (/ (- (length lst) 1) 2) lst))

(defun part1 (env)
  (let ((corners (find-corners env)))
    (multiple-value-bind
          (p1 p2)
          (find-corner-pairs corners env)
      (let ((m1 (midpoint (dijkstra-path env (first p1) (first (rest p1)))))
            (m2 (midpoint (dijkstra-path env (first p2) (first (rest p2))))))
        (midpoint (dijkstra-path env m1 m2))))))

(defun manhattan-distance (x1 y1 x2 y2)
  (+ (abs (- x1 x2)) (abs (- y1 y2))))

(defun part2 (env)
  (let ((d1 (- (length (dijkstra-path env 1 2026)) 1))
        (d2 (- (length (dijkstra-path env 2 2026)) 1))
        (d3 (- (length (dijkstra-path env 3 2026)) 1)))
    (loop for x from -2000 to 2000 do
      (loop for y from -2000 to 2000 do
        (when (and (= d1 (manhattan-distance x y 47 30))
                   (= d2 (manhattan-distance x y 29 59))
                   (= d3 (manhattan-distance x y 56 35)))
          (return-from part2 (list x y)))))))

(defun run ()
  (let ((env (parse *input*)))
    (format t "Part 1: ~A~%" (part1 env))
    (format t "Part 2: ~A~%" (part2 env))))
