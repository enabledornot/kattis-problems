#include <stdio.h>
#include <stdlib.h>
char getVal(char** lines, int i, int j, int isRow) {
    if (isRow) {
        return lines[i][j];
    }
    else {
        return lines[j][i];
    }
}
int checkDim(char** lines, int numLines, int row, int isRow) {
    char lastC = '_';
    int lastCnt = 0;
    int countB = 0;
    for(int i = 0; i < numLines; i++) {
        char current = getVal(lines, row, i, isRow);
        if (current == lastC) {
            lastCnt += 1;
        }
        else {
            lastC = current;
            lastCnt = 1;
        }
        if (lastCnt >= 3) {
            return 0;
        }
        if (current == 'B') {
            countB += 1;
        }
    }
    if (countB != numLines/2) {
        return 0;
    }
    return 1;
}
int checkAll(char** lines, int numLines) {
    for(int i = 0; i < numLines; i++) {
        if(!checkDim(lines, numLines, i, 0)) {
            return 0;
        }
        if(!checkDim(lines, numLines, i, 1)) {
            return 0;
        }
    }
    return 1;
}
int main() {
    int numLines;
    scanf("%d\n",&numLines);
    char** lines = malloc(sizeof(char*) * numLines);
    for(int i = 0; i < numLines; i++) {
        char* line = malloc(sizeof(char) * (numLines+2));
        fgets(line, numLines+2, stdin);
        lines[i] = line;
    }
    printf("%d\n",checkAll(lines, numLines));
}