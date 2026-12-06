import sys

square_input = sys.stdin.read()
print(f"Character count: {len(square_input)}")

square = [] # bruh [[]] already contains an empty array
for line in square_input.splitlines():
  square_line = []
  for c in line:
    if c == '#':
      square_line.append(1)
    else:
      square_line.append(0)
  square.append(square_line)

print(len(square), "poop", len(square[1]))
# top and left sides
#dp = [[0] * len(square[0]) + 1  for _ in range(len(square) + 1)]
squares = 0
for i in range(len(square)):
  for j in range(len(square[0])):
    # each house that starts at said corner

    for ii in range(len(square) - i - 1): # the marking corner corner
      i2 = i + ii + 1 # the corner index
      j2 = j + ii + 1
      if i2 >= len(square):
        break
      if j2 >= len(square):
        break
      for offset in range(ii + 1): # for each corner (square) 
        # check corners
        if (square[i][j + offset] == 1) and (square[i + offset][j2]) == 1 and (square[i2][j2 - offset] == 1) and (square[i2 - offset][j] == 1):
          squares += 1

print(squares)

