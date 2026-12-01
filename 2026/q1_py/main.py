from collections import defaultdict

def main():
    nums = defaultdict(int)
    with open("input", "r") as input:
        for line in input:
            nums[int(line.strip())] += 1
    vals = (sorted(nums.items(), key=lambda item: item[1]))
    most_common = vals[-1][0] * vals[-2][0] * vals[-3][0]
    print(most_common)
    least_common = vals[0][0] * vals[1][0] * vals[2][0]
    print(least_common)


if __name__ == "__main__":
    main()
