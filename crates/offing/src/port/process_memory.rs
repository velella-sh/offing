//! Native process memory statistics shared by the Rust port.

/// Resident memory of the current process in bytes, or `None` when unavailable.
pub fn used_bytes() -> Option<f64> {
    native_used_bytes()
}

#[cfg(any(target_os = "linux", test))]
fn parse_proc_status_rss(status: &str) -> Option<f64> {
    status.lines().find_map(|line| {
        let kilobytes = line
            .strip_prefix("VmRSS:")?
            .trim()
            .strip_suffix("kB")?
            .trim()
            .parse::<f64>()
            .ok()?;
        kilobytes.is_finite().then_some(kilobytes * 1024.0)
    })
}

#[cfg(target_os = "linux")]
fn native_used_bytes() -> Option<f64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    parse_proc_status_rss(&status)
}

#[cfg(target_os = "macos")]
fn native_used_bytes() -> Option<f64> {
    macos::resident_size_bytes()
}

#[cfg(target_os = "macos")]
mod macos {
    use std::mem::size_of;

    #[repr(C)]
    struct TimeValue {
        seconds: i32,
        microseconds: i32,
    }

    #[repr(C)]
    struct MachTaskBasicInfo {
        virtual_size: u64,
        resident_size: u64,
        resident_size_max: u64,
        user_time: TimeValue,
        system_time: TimeValue,
        policy: i32,
        suspend_count: i32,
    }

    const MACH_TASK_BASIC_INFO: u32 = 20;
    const KERN_SUCCESS: i32 = 0;

    #[link(name = "System")]
    unsafe extern "C" {
        static mach_task_self_: u32;
        fn task_info(
            target_task: u32,
            flavor: u32,
            task_info_out: *mut i32,
            task_info_out_cnt: *mut u32,
        ) -> i32;
    }

    pub(super) fn resident_size_bytes() -> Option<f64> {
        let mut info = MachTaskBasicInfo {
            virtual_size: 0,
            resident_size: 0,
            resident_size_max: 0,
            user_time: TimeValue {
                seconds: 0,
                microseconds: 0,
            },
            system_time: TimeValue {
                seconds: 0,
                microseconds: 0,
            },
            policy: 0,
            suspend_count: 0,
        };
        let mut count = (size_of::<MachTaskBasicInfo>() / size_of::<u32>()) as u32;
        // SAFETY: `info` is a writable buffer of the requested Mach struct size.
        let result = unsafe {
            task_info(
                mach_task_self_,
                MACH_TASK_BASIC_INFO,
                &mut info as *mut MachTaskBasicInfo as *mut i32,
                &mut count,
            )
        };
        (result == KERN_SUCCESS).then_some(info.resident_size as f64)
    }
}

#[cfg(target_os = "windows")]
fn native_used_bytes() -> Option<f64> {
    windows::working_set_bytes()
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn native_used_bytes() -> Option<f64> {
    None
}

#[cfg(target_os = "windows")]
mod windows {
    use std::ffi::c_void;
    use std::mem::size_of;

    #[repr(C)]
    struct ProcessMemoryCounters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
    }

    #[link(name = "psapi")]
    unsafe extern "system" {
        fn GetProcessMemoryInfo(
            process: *mut c_void,
            counters: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
    }

    pub(super) fn working_set_bytes() -> Option<f64> {
        let mut counters = ProcessMemoryCounters {
            cb: size_of::<ProcessMemoryCounters>() as u32,
            page_fault_count: 0,
            peak_working_set_size: 0,
            working_set_size: 0,
            quota_peak_paged_pool_usage: 0,
            quota_paged_pool_usage: 0,
            quota_peak_non_paged_pool_usage: 0,
            quota_non_paged_pool_usage: 0,
            pagefile_usage: 0,
            peak_pagefile_usage: 0,
        };
        // SAFETY: `counters` is writable and its `cb` is set to the struct size.
        let succeeded =
            unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.cb) };
        (succeeded != 0).then_some(counters.working_set_size as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_linux_rss_from_status_kilobytes_without_page_size() {
        let status = "Name:\tfixture\nVmRSS:\t   2048 kB\n";
        assert_eq!(parse_proc_status_rss(status), Some(2048.0 * 1024.0));
        assert_eq!(parse_proc_status_rss("Name:\tfixture\n"), None);
        assert_eq!(parse_proc_status_rss("VmRSS:\t NaN kB\n"), None);
    }

    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    #[test]
    fn reads_current_process_resident_memory() {
        let used = used_bytes().expect("supported platform reports process memory");
        assert!(used > 0.0, "resident memory must be positive, got {used}");
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    #[test]
    fn unsupported_platform_reports_no_memory() {
        assert_eq!(used_bytes(), None);
    }
}
