//! What the system unit of the jobs needs from the program: the cgroup in which the limits of each
//! container hold, the file system of the job folders, and the files that the admin step installs.

pub mod cgroup;
pub mod disk;
pub mod setup;
