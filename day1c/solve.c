#include <stdio.h>
#include <string.h>
#include <fcntl.h>
#include <unistd.h>
#define NullFlags 0


int main(){
  char* filename = "./AOCinput";
  int fd;

  fd = open(filename,NullFlags);
  // fread();
  close(fd);
  return 0;
}
