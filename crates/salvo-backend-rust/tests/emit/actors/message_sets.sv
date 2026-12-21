// An actor effect's message set is an enum of its own on Rust [rs-union-enum].

//--- a_message_set_is_its_effects_enum
// [rs-union-enum] The set is `Parcel__Message`, a variant per message holding its struct, apart
// from the struct of a message named `message`.
//~ emits: pub enum Parcel__Message {
//~|     Message(crate::Parcel_Message),
//~|     Other(crate::Parcel_Other),
//~|}
//~ !emits: crate::unions::Union
actor effect Parcel {
    send fn message(n: Int)
    send fn other(n: Int)
}

handler Sink() for Parcel {
    mailbox { capacity: 16 }
    state { total: Int = 0 }
    send fn sent(m: message[Parcel]) => !m {
        when m {
            is .Message m_message { total = total + m_message.n }
            is .Other m_other { total = total - m_other.n }
        }
    }
}

fn main() [use, spawn] {
    let p = pool(1)
    let parcel = spawn Sink() on p
    parcel.message(1)
}
