CXX = g++

build: build/main.o build/day2.o
	$(CXX) $^ -o aocpp

build/%.o: src/%.cpp
	$(CXX) -c $^ -o $@

clean:
	rm -f build/*.o
	rm -f aocpp
