//! The job object holding a run's processes: the one it starts and everything that one starts. Stop ends them all at
//! once. A job ends its processes when its last handle closes, so a crash of the app ends every run in progress too.

use std::io;

/// A run's processes, held together so they can be ended as one.
#[cfg(windows)]
pub struct ProcessTree {
    job: std::os::windows::io::OwnedHandle,
}

#[cfg(windows)]
impl ProcessTree {
    /// A new, empty job that ends its processes when it closes.
    pub fn new() -> io::Result<Self> {
        use std::os::windows::io::{FromRawHandle, OwnedHandle};
        use std::ptr;

        use windows_sys::Win32::System::JobObjects::CreateJobObjectW;

        // SAFETY: null attributes and name are allowed: a default, unnamed job.
        let handle = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `handle` is a new, valid handle that nothing else owns.
        let tree = Self {
            job: unsafe { OwnedHandle::from_raw_handle(handle) },
        };
        tree.set_end_on_close(true)?;
        Ok(tree)
    }

    /// Puts the process `process_id` in the job. What it starts from then on joins the job too.
    pub fn add(&self, process_id: u32) -> io::Result<()> {
        use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

        use windows_sys::Win32::System::JobObjects::AssignProcessToJobObject;
        use windows_sys::Win32::System::Threading::{
            OpenProcess, PROCESS_SET_QUOTA, PROCESS_TERMINATE,
        };

        // SAFETY: a plain call; the result is checked below.
        let handle = unsafe { OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, 0, process_id) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a new handle that nothing else owns; closed when this drops.
        let process = unsafe { OwnedHandle::from_raw_handle(handle) };
        // SAFETY: both handles are open for the call.
        if unsafe { AssignProcessToJobObject(self.job.as_raw_handle(), process.as_raw_handle()) }
            == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// Ends every process in the job.
    pub fn end(&self) {
        use std::os::windows::io::AsRawHandle;

        use windows_sys::Win32::System::JobObjects::TerminateJobObject;

        // SAFETY: `job` is open until this is dropped. Ending an empty job does nothing.
        unsafe { TerminateJobObject(self.job.as_raw_handle(), 1) };
    }

    /// Lets the processes still in the job outlive it: once a run's own process has ended by itself, what it started
    /// in the background (an app a script opened) is the user's, and closing the run's tab must not end it.
    pub fn release(&self) {
        // Best effort: if Windows refuses, closing the job ends them, as it would have without this.
        let _ = self.set_end_on_close(false);
    }

    fn set_end_on_close(&self, end_on_close: bool) -> io::Result<()> {
        use std::mem;
        use std::os::windows::io::AsRawHandle;

        use windows_sys::Win32::System::JobObjects::{
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JobObjectExtendedLimitInformation, SetInformationJobObject,
        };

        // SAFETY: the struct is plain data, for which all zeros is a valid value.
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { mem::zeroed() };
        if end_on_close {
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        }
        // SAFETY: the pointer and size describe `limits`, which outlives the call.
        let set = unsafe {
            SetInformationJobObject(
                self.job.as_raw_handle(),
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        if set == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// How many processes of the job are still running.
    #[cfg(test)]
    pub fn active_processes(&self) -> u32 {
        use std::mem;
        use std::os::windows::io::AsRawHandle;
        use std::ptr;

        use windows_sys::Win32::System::JobObjects::{
            JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JobObjectBasicAccountingInformation,
            QueryInformationJobObject,
        };

        // SAFETY: plain data, for which all zeros is a valid value.
        let mut accounting: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = unsafe { mem::zeroed() };
        // SAFETY: the pointer and size describe `accounting`, which outlives the call.
        let read = unsafe {
            QueryInformationJobObject(
                self.job.as_raw_handle(),
                JobObjectBasicAccountingInformation,
                (&raw mut accounting).cast(),
                mem::size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                ptr::null_mut(),
            )
        };
        assert_ne!(read, 0, "the job's accounting can be read");
        accounting.ActiveProcesses
    }
}

/// Elsewhere than Windows, runs are not grouped: only the started process is ended, by the pseudo-terminal closing.
#[cfg(not(windows))]
pub struct ProcessTree;

#[cfg(not(windows))]
impl ProcessTree {
    pub fn new() -> io::Result<Self> {
        Ok(Self)
    }

    pub fn add(&self, _process_id: u32) -> io::Result<()> {
        Ok(())
    }

    pub fn end(&self) {}

    pub fn release(&self) {}
}
