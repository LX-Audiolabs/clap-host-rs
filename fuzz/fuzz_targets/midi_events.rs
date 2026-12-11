#![no_main]

use clap_host_core::events::{Dialect, EvList};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let messages = data.chunks_exact(3).take(1024);
    for dialect in [Dialect::Midi, Dialect::Clap, Dialect::None] {
        let mut events = EvList::with_capacity(messages.len());
        for (time, msg) in messages.clone().enumerate() {
            events.push_midi([msg[0], msg[1], msg[2]], dialect, time as u32);
        }
        let input = events.as_input_events();
        let size = unsafe { input.size.unwrap()(&input) };
        assert!(size as usize <= messages.len());
        for index in 0..size {
            let event = unsafe { input.get.unwrap()(&input, index) };
            assert!(!event.is_null());
            assert!(unsafe { (*event).time } < messages.len() as u32);
        }
        assert!(unsafe { input.get.unwrap()(&input, size) }.is_null());
        events.clear();
        let input = events.as_input_events();
        assert_eq!(unsafe { input.size.unwrap()(&input) }, 0);
    }
});
