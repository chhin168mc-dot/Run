/// The structure box a piece's `bounding_box` answers, in world blocks.
pub use nokor_core::bounding_box::BoundingBox;
pub use nokor_core::equipment_slot::EquipmentSlot;
pub use nokor_core::identifier::Identifier;
/// A level's key (`LevelDimension::Custom`).
pub use nokor_core::level_key::LevelKey;
pub use nokor_core::nbt::Compound;
pub use nokor_core::nbt::Tag;
pub use nokor_core::use_animation::UseAnimation;
pub use {
    nokor_core::{
        connection_kind::ConnectionKind, dimension::Dimension as LevelDimension,
        neighbour_update::NeighbourUpdate,
    },
    nokor_mod_runtime::attachments::{
        AttachmentCodec, AttachmentError, AttachmentForm, AttachmentPolicy, AttachmentStore,
        AttachmentType, AttachmentValue, AttachmentWrite, Holder,
    },
};
// hidden: the game's maps behind the store, not part of the mod surface
#[doc(hidden)]
pub use nokor_mod_runtime::attachments::{AttachmentAccess, AttachmentHost, Attachments};
