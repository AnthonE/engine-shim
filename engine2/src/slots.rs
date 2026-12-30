// Written by gen/ from s&box's managed interop (Interop.Engine.cs): do not edit.
// igen_engine: 3153 native slots, 75 managed callbacks, hash -49752348.
#![allow(non_camel_case_types, dead_code, unused_unsafe, clippy::all)]
use crate::trace::hit;
use crate::trace::debug_error;
pub const HASH: i32 = -49752348;
pub const MANAGED: usize = 75;
pub const SLOTS: usize = 3153;

pub const M_SandboxAudio_AudioOutput_OnDemand: usize = 0;
pub const M_Sandbox_ConVarSystem_RegisterNativeVar: usize = 1;
pub const M_Sandbox_ConVarSystem_RegisterNativeCommand: usize = 2;
pub const M_Sandbox_ConVarSystem_OnConVarChanged: usize = 3;
pub const M_Sandbox_ConVarSystem_OnNativeConVarChanged: usize = 4;
pub const M_SndbxDgnstcs_Logging_RegisterEngineLogger: usize = 5;
pub const M_SndbxDgnstcs_Logging_PrintNative: usize = 6;
pub const M_SandboxEngine_Bootstrap_EnvironmentExit: usize = 7;
pub const M_SandboxEngine_ConsoleConfig_Initialize: usize = 8;
pub const M_SandboxEngine_GameWindow_Present: usize = 9;
pub const M_SandboxEngine_InputRouter_CloseApplication: usize = 10;
pub const M_SandboxEngine_SystemInfo_Set: usize = 11;
pub const M_SandboxEngine_WindowInput_OnWindowDestroyed: usize = 12;
pub const M_Sandbox_EngineLoop_OnClientOutput: usize = 13;
pub const M_Sandbox_HandleIndex_RegisterHandle: usize = 14;
pub const M_Sandbox_HandleIndex_FreeHandle: usize = 15;
pub const M_Sndbxntrnl_Cmpldsstpgrdr_UpgradeCompiled: usize = 16;
pub const M_SandboxPhysics_PhysicsEngine_OnPhysicsJointBreak: usize = 17;
pub const M_SandboxPhysics_PhysicsEngine_OnActive: usize = 18;
pub const M_Sandbox_RealTime_Update: usize = 19;
pub const M_Sandbox_Resource_OnResourceReloaded: usize = 20;
pub const M_Sandbox_Resource_OnResourceLoaded: usize = 21;
pub const M_Sandbox_Resource_OnGuidChanged: usize = 22;
pub const M_Sandbox_Resource_OnResourcePathChanged: usize = 23;
pub const M_SndbxSrvcs_ServerList_OnServerResponded: usize = 24;
pub const M_SndbxSrvcs_ServerList_OnFinished: usize = 25;
pub const M_SndbxStmp_Callbacks_SteamApiCallCompleted: usize = 26;
pub const M_SndbxStmp_Callbacks_SteamShutdown: usize = 27;
pub const M_SndbxStmp_Callbacks_WebAuthTicketReceived: usize = 28;
pub const M_SndbxStmp_Callbacks_NewUrlLaunchParameters: usize = 29;
pub const M_SndbxStmp_Callbacks_ValidateAuthTicket: usize = 30;
pub const M_SndbxStmp_Callbacks_FriendChanged: usize = 31;
pub const M_SndbxStmp_Callbacks_GameRichPresenceJoinRequested: usize = 32;
pub const M_SndbxStmp_Callbacks_GameServerChangeRequested: usize = 33;
pub const M_SndbxStmp_Callbacks_GameLobbyJoinRequested: usize = 34;
pub const M_SndbxStmp_Callbacks_InventoryDefinitionsUpdated: usize = 35;
pub const M_SndbxStmp_Callbacks_InventoryPricesUpdated: usize = 36;
pub const M_SndbxStmp_Callbacks_ItemInstalled: usize = 37;
pub const M_SndbxStmp_Callbacks_ItemDownloadFinished: usize = 38;
pub const M_SndbxStmp_Callbacks_WorkshopSubscriptionsChanged: usize = 39;
pub const M_SndbxStmp_Callbacks_WorkshopQueryCompleted: usize = 40;
pub const M_SndbxStmp_Callbacks_ServerRulesReceived: usize = 41;
pub const M_SndbxStmp_Callbacks_ServerPlayersReceived: usize = 42;
pub const M_SndbxStmp_Callbacks_BrowserNeedsPaint: usize = 43;
pub const M_SndbxStmp_Callbacks_BrowserAllowsNavigation: usize = 44;
pub const M_SndbxStmp_Callbacks_BrowserUrlChanged: usize = 45;
pub const M_SndbxStmp_Callbacks_BrowserTitleChanged: usize = 46;
pub const M_SndbxStmp_Callbacks_BrowserFinishedRequest: usize = 47;
pub const M_SndbxStmp_Callbacks_BrowserSetCursor: usize = 48;
pub const M_SndbxStmp_Callbacks_SteamServersConnected: usize = 49;
pub const M_SndbxStmp_Callbacks_SteamServerConnectFailure: usize = 50;
pub const M_SndbxStmp_Callbacks_SteamServersDisconnected: usize = 51;
pub const M_SndbxStmp_Callbacks_LobbyInvite: usize = 52;
pub const M_SndbxStmp_Callbacks_LobbyMemberEntered: usize = 53;
pub const M_SndbxStmp_Callbacks_LobbyMemberLeft: usize = 54;
pub const M_SndbxStmp_Callbacks_LobbyEntered: usize = 55;
pub const M_SndbxStmp_Callbacks_LobbyDataUpdated: usize = 56;
pub const M_SndbxStmp_Callbacks_LobbyChatMessage: usize = 57;
pub const M_SndbxStmp_Callbacks_NetworkingDebugOutput: usize = 58;
pub const M_SndbxStmp_Callbacks_SocketConnected: usize = 59;
pub const M_SndbxStmp_Callbacks_SocketDisconnected: usize = 60;
pub const M_SndbxStmp_Callbacks_ShouldAcceptConnection: usize = 61;
pub const M_SndbxStmp_Callbacks_Disconnected: usize = 62;
pub const M_SndbxStmp_Callbacks_ShouldAcceptSession: usize = 63;
pub const M_SndbxStmp_Callbacks_MessagingSessionAccepted: usize = 64;
pub const M_SndbxStmp_Callbacks_MessagingSessionFailed: usize = 65;
pub const M_Sandbox_VideoPlayer_OnInitAudioInternal: usize = 66;
pub const M_Sandbox_VideoPlayer_OnFreeAudioInternal: usize = 67;
pub const M_Sandbox_VideoPlayer_OnTextureDataInternal: usize = 68;
pub const M_Sandbox_VideoPlayer_OnLoadedInternal: usize = 69;
pub const M_Sandbox_VideoPlayer_WantsTextureData: usize = 70;
pub const M_Sandbox_VideoPlayer_WantsPlanes: usize = 71;
pub const M_Sandbox_VideoPlayer_OnPlanesInternal: usize = 72;
pub const M_Sandbox_VideoPlayer_OnFinishedInternal: usize = 73;
pub const M_Sandbox_VideoPlayer_OnRepeatedInternal: usize = 74;

pub const PROP__CAttachment_m_nInfluences: u32 = 1;
pub const PROP__CAttachment_m_bIgnoreRotation: u32 = 2;
pub const PROP__CHitBox_m_vMinBounds: u32 = 3;
pub const PROP__CHitBox_m_vMaxBounds: u32 = 4;
pub const PROP__CHitBox_m_flShapeRadius: u32 = 5;
pub const PROP__CHitBox_m_nBoneNameHash: u32 = 6;
pub const PROP__CHitBox_m_cRenderColor: u32 = 7;
pub const PROP__CHitBox_m_nHitBoxIndex: u32 = 8;
pub const PROP__CHitBox_m_nShapeType: u32 = 9;
pub const PROP__CHitBox_m_bForcedTransform: u32 = 10;
pub const PROP__CHitBox_m_bTranslationOnly: u32 = 11;
pub const PROP__CHitBox_m_bVisible: u32 = 12;
pub const PROP__CHitBox_m_bSelected: u32 = 13;
pub const PROP_InitializationPhase: u32 = 14;
pub const PROP_SteamAppId: u32 = 15;
pub const PROP_DefaultMeshGroupMask: u32 = 16;
pub const PROP_Transform: u32 = 17;
pub const PROP_SequenceCycle: u32 = 18;
pub const PROP_ShouldUseAnimGraph: u32 = 19;
pub const PROP_PlaybackRate: u32 = 20;
pub const PROP_Mass: u32 = 21;
pub const PROP__CPhysBodyDesc_m_flMass: u32 = 22;
pub const PROP__CPhysBodyDesc_m_flInertiaScale: u32 = 23;
pub const PROP__CPhysBodyDesc_m_flLinearDamping: u32 = 24;
pub const PROP__CPhysBodyDesc_m_flAngularDamping: u32 = 25;
pub const PROP__CPhysSrfcPrprts_m_nameHash: u32 = 26;
pub const PROP__CPhysSrfcPrprts_m_baseNameHash: u32 = 27;
pub const PROP__CPhysSrfcPrprts_m_nIndex: u32 = 28;
pub const PROP__CPhysSrfcPrprts_m_nBaseIndex: u32 = 29;
pub const PROP__CPhysSrfcPrprts_m_AudioSurface: u32 = 30;
pub const PROP__CPhysSrfcPrprts_m_bHasScrapeSounds: u32 = 31;
pub const PROP__CPhysSrfcPrprts_m_bHidden: u32 = 32;
pub const PROP__CPhysicsData_m_nFlags: u32 = 33;
pub const PROP__CSmplPCMWvDt_m_nFormat: u32 = 34;
pub const PROP__CSmplPCMWvDt_m_nSampleRate: u32 = 35;
pub const PROP__CSmplPCMWvDt_m_nChannels: u32 = 36;
pub const PROP__CSmplPCMWvDt_m_nSampleCount: u32 = 37;
pub const PROP__CSmplPCMWvDt_m_nBits: u32 = 38;
pub const PROP__CSmplPCMWvDt_m_flDuration: u32 = 39;
pub const PROP_Repeat: u32 = 40;
pub const PROP_Value: u32 = 41;
pub const PROP_AngularVelocity: u32 = 42;
pub const PROP_TotalMass: u32 = 43;
pub const PROP_LinearDamping: u32 = 44;
pub const PROP_AngularDamping: u32 = 45;
pub const PROP_GravityScale: u32 = 46;
pub const PROP_LocalMassCenter: u32 = 47;
pub const PROP_OverrideMassCenter: u32 = 48;
pub const PROP_Position: u32 = 49;
pub const PROP_Orientation: u32 = 50;
pub const PROP_LinearVelocity: u32 = 51;
pub const PROP_SleepThreshold: u32 = 52;
pub const PROP_Type: u32 = 53;
pub const PROP_LinearSpring: u32 = 54;
pub const PROP_AngularSpring: u32 = 55;
pub const PROP_MinLength: u32 = 56;
pub const PROP_MaxLength: u32 = 57;
pub const PROP_MinForce: u32 = 58;
pub const PROP_MaxForce: u32 = 59;
pub const PROP_Friction: u32 = 60;
pub const PROP_MaxLinearImpulse: u32 = 61;
pub const PROP_MaxAngularImpulse: u32 = 62;
pub const PROP_MaxVelocityForce: u32 = 63;
pub const PROP_MaxVelocityTorque: u32 = 64;
pub const PROP_LinearHertz: u32 = 65;
pub const PROP_LinearDampingRatio: u32 = 66;
pub const PROP_AngularHertz: u32 = 67;
pub const PROP_AngularDampingRatio: u32 = 68;
pub const PROP_MaxSpringForce: u32 = 69;
pub const PROP_MaxSpringTorque: u32 = 70;
pub const PROP_SuspensionHertz: u32 = 71;
pub const PROP_SuspensionDampingRatio: u32 = 72;
pub const PROP_SpinMotorSpeed: u32 = 73;
pub const PROP_MaxSpinTorque: u32 = 74;
pub const PROP_SteeringHertz: u32 = 75;
pub const PROP_SteeringDampingRatio: u32 = 76;
pub const PROP_MaxSteeringTorque: u32 = 77;
pub const PROP_TargetSteeringAngle: u32 = 78;
pub const PROP_Hertz: u32 = 79;
pub const PROP_DampingRatio: u32 = 80;
pub const PROP_MaxTorque: u32 = 81;
pub const PROP_LocalVelocity: u32 = 82;
pub const PROP_Gravity: u32 = 83;
pub const PROP_Simulation: u32 = 84;
pub const PROP_ValueBool: u32 = 85;
pub const PROP_ValueInt: u32 = 86;
pub const PROP_ValueInt64: u32 = 87;
pub const PROP_ValueUint64: u32 = 88;
pub const PROP_ValueFloat: u32 = 89;
pub const PROP_ValueDouble: u32 = 90;
pub const PROP__RnCapsuleDesc_t_m_Capsule: u32 = 91;
pub const PROP__RnCapsuleDesc_t_m_nCollisionAttributeIndex: u32 = 92;
pub const PROP__RnCapsuleDesc_t_m_nSurfacePropertyIndex: u32 = 93;
pub const PROP__RnHullDesc_t_m_nCollisionAttributeIndex: u32 = 94;
pub const PROP__RnHullDesc_t_m_nSurfacePropertyIndex: u32 = 95;
pub const PROP__RnMeshDesc_t_m_nCollisionAttributeIndex: u32 = 96;
pub const PROP__RnMeshDesc_t_m_nSurfacePropertyIndex: u32 = 97;
pub const PROP__RnSphereDesc_t_m_Sphere: u32 = 98;
pub const PROP__RnSphereDesc_t_m_nCollisionAttributeIndex: u32 = 99;
pub const PROP__RnSphereDesc_t_m_nSurfacePropertyIndex: u32 = 100;
pub const PROP__VPhysXBodyPart_t_m_nFlags: u32 = 101;
pub const PROP__VPhysXBodyPart_t_m_flMass: u32 = 102;
pub const PROP__VPhysXBodyPart_t_m_nCollisionAttributeIndex: u32 = 103;
pub const PROP__VPhysXBodyPart_t_m_flInertiaScale: u32 = 104;
pub const PROP__VPhysXBodyPart_t_m_flLinearDamping: u32 = 105;
pub const PROP__VPhysXBodyPart_t_m_flAngularDamping: u32 = 106;
pub const PROP__VPhysXBodyPart_t_m_flGravityScale: u32 = 107;
pub const PROP__VPhysXBodyPart_t_m_bOverrideMassCenter: u32 = 108;
pub const PROP__VPhysXBodyPart_t_m_vMassCenterOverride: u32 = 109;
pub const PROP_LinearLimitMin: u32 = 110;
pub const PROP_LinearLimitMax: u32 = 111;
pub const PROP_SwingLimitMin: u32 = 112;
pub const PROP_SwingLimitMax: u32 = 113;
pub const PROP_TwistLimitMin: u32 = 114;
pub const PROP_TwistLimitMax: u32 = 115;
pub const PROP__VPhysXJoint_t_m_nType: u32 = 116;
pub const PROP__VPhysXJoint_t_m_nBody1: u32 = 117;
pub const PROP__VPhysXJoint_t_m_nBody2: u32 = 118;
pub const PROP__VPhysXJoint_t_m_nFlags: u32 = 119;
pub const PROP__VPhysXJoint_t_m_bEnableCollision: u32 = 120;
pub const PROP__VPhysXJoint_t_m_bEnableLinearLimit: u32 = 121;
pub const PROP__VPhysXJoint_t_m_bEnableLinearMotor: u32 = 122;
pub const PROP__VPhysXJoint_t_m_vLinearTargetVelocity: u32 = 123;
pub const PROP__VPhysXJoint_t_m_flMaxForce: u32 = 124;
pub const PROP__VPhysXJoint_t_m_bEnableSwingLimit: u32 = 125;
pub const PROP__VPhysXJoint_t_m_bEnableTwistLimit: u32 = 126;
pub const PROP__VPhysXJoint_t_m_bEnableAngularMotor: u32 = 127;
pub const PROP__VPhysXJoint_t_m_vAngularTargetVelocity: u32 = 128;
pub const PROP__VPhysXJoint_t_m_flMaxTorque: u32 = 129;
pub const PROP__VPhysXJoint_t_m_flLinearFrequency: u32 = 130;
pub const PROP__VPhysXJoint_t_m_flLinearDampingRatio: u32 = 131;
pub const PROP__VPhysXJoint_t_m_flAngularFrequency: u32 = 132;
pub const PROP__VPhysXJoint_t_m_flAngularDampingRatio: u32 = 133;
pub const PROP__VPhysXJoint_t_m_flLinearStrength: u32 = 134;
pub const PROP__VPhysXJoint_t_m_flAngularStrength: u32 = 135;
pub const PROP__VPhysXJoint_t_m_bLinearMotorIsSpring: u32 = 136;
pub const PROP__VPhysXJoint_t_m_bAngularMotorIsSpring: u32 = 137;
pub const PROP__VPhysXJoint_t_m_flLinearTargetPosition: u32 = 138;
pub const PROP__VPhysXJoint_t_m_flAngularTargetAngle: u32 = 139;
pub const PROP__VPhysXJoint_t_m_qAngularTargetRotation: u32 = 140;
pub const PROP__VPhysXJoint_t_m_bOverrideFriction: u32 = 141;
pub const PROP__VPhysXJoint_t_m_flFriction: u32 = 142;
pub const PROP__VPhysXJoint_t_m_Frame1: u32 = 143;
pub const PROP__VPhysXJoint_t_m_Frame2: u32 = 144;

/// Sandbox.InteropData, 16 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Sandbox_InteropData {
    pub f_data: usize,
    pub f_byteLength: i32,
    pub f_needsFree: u32,
}
const _: () = assert!(core::mem::size_of::<S_Sandbox_InteropData>() == 16);

/// System.Guid, 16 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_System_Guid {
    pub f__a: i32,
    pub f__b: i16,
    pub f__c: i16,
    pub f__d: u8,
    pub f__e: u8,
    pub f__f: u8,
    pub f__g: u8,
    pub f__h: u8,
    pub f__i: u8,
    pub f__j: u8,
    pub f__k: u8,
}
const _: () = assert!(core::mem::size_of::<S_System_Guid>() == 16);

/// System.Numerics.Vector3, 12 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_System_Numerics_Vector3 {
    pub f_X: f32,
    pub f_Y: f32,
    pub f_Z: f32,
}
const _: () = assert!(core::mem::size_of::<S_System_Numerics_Vector3>() == 12);

/// Vector3, 12 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Vector3 {
    pub f__vec: S_System_Numerics_Vector3,
}
const _: () = assert!(core::mem::size_of::<S_Vector3>() == 12);

/// System.Numerics.Quaternion, 16 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_System_Numerics_Quaternion {
    pub f_X: f32,
    pub f_Y: f32,
    pub f_Z: f32,
    pub f_W: f32,
}
const _: () = assert!(core::mem::size_of::<S_System_Numerics_Quaternion>() == 16);

/// Rotation, 16 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Rotation {
    pub f__quat: S_System_Numerics_Quaternion,
}
const _: () = assert!(core::mem::size_of::<S_Rotation>() == 16);

/// Transform, 40 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Transform {
    pub f_Position: S_Vector3,
    pub f_Scale: S_Vector3,
    pub f_Rotation: S_Rotation,
}
const _: () = assert!(core::mem::size_of::<S_Transform>() == 40);

/// Sandbox.StringToken, 4 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Sandbox_StringToken {
    pub f_Value: u32,
}
const _: () = assert!(core::mem::size_of::<S_Sandbox_StringToken>() == 4);

/// System.Numerics.Matrix4x4, 64 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_System_Numerics_Matrix4x4 {
    pub f_M11: f32,
    pub f_M12: f32,
    pub f_M13: f32,
    pub f_M14: f32,
    pub f_M21: f32,
    pub f_M22: f32,
    pub f_M23: f32,
    pub f_M24: f32,
    pub f_M31: f32,
    pub f_M32: f32,
    pub f_M33: f32,
    pub f_M34: f32,
    pub f_M41: f32,
    pub f_M42: f32,
    pub f_M43: f32,
    pub f_M44: f32,
}
const _: () = assert!(core::mem::size_of::<S_System_Numerics_Matrix4x4>() == 64);

/// Matrix, 64 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Matrix {
    pub f__numerics: S_System_Numerics_Matrix4x4,
}
const _: () = assert!(core::mem::size_of::<S_Matrix>() == 64);

/// Angles, 12 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Angles {
    pub f_pitch: f32,
    pub f_yaw: f32,
    pub f_roll: f32,
}
const _: () = assert!(core::mem::size_of::<S_Angles>() == 12);

/// Color32, 4 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Color32 {
    pub f_r: u8,
    pub f_g: u8,
    pub f_b: u8,
    pub f_a: u8,
}
const _: () = assert!(core::mem::size_of::<S_Color32>() == 4);

/// BBox, 24 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_BBox {
    pub f_Mins: S_Vector3,
    pub f_Maxs: S_Vector3,
}
const _: () = assert!(core::mem::size_of::<S_BBox>() == 24);

/// System.Numerics.Vector4, 16 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_System_Numerics_Vector4 {
    pub f_X: f32,
    pub f_Y: f32,
    pub f_Z: f32,
    pub f_W: f32,
}
const _: () = assert!(core::mem::size_of::<S_System_Numerics_Vector4>() == 16);

/// Vector4, 16 bytes, Pack 16, explicit
#[repr(C, packed)] #[derive(Clone, Copy)]
pub struct S_Vector4 {
    pub f__vec: S_System_Numerics_Vector4,
}
const _: () = assert!(core::mem::size_of::<S_Vector4>() == 16);

/// System.Numerics.Vector2, 8 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_System_Numerics_Vector2 {
    pub f_X: f32,
    pub f_Y: f32,
}
const _: () = assert!(core::mem::size_of::<S_System_Numerics_Vector2>() == 8);

/// Vector2, 8 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Vector2 {
    pub f__vec: S_System_Numerics_Vector2,
}
const _: () = assert!(core::mem::size_of::<S_Vector2>() == 8);

/// MeshTraceOutput, 120 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_MeshTraceOutput {
    pub f_distance: f32,
    pub f_position: S_Vector3,
    pub f_normal: S_Vector3,
    pub f_material: usize,
    pub f_transform: S_Transform,
    pub f_sceneobjectHandle: i32,
    pub f_triangleIndex: i32,
    pub f_uv: S_Vector2,
    pub f_v0: usize,
    pub f_v1: usize,
    pub f_v2: usize,
}
const _: () = assert!(core::mem::size_of::<S_MeshTraceOutput>() == 120);

/// PhysicsTrace+Result, 136 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_PhysicsTrace_Result {
    pub f_StartPos: S_Vector3,
    pub f_EndPos: S_Vector3,
    pub f_HitPos: S_Vector3,
    pub f_Normal: S_Vector3,
    pub f_Fraction: f32,
    pub f_StartedInSolid: u8,
    pub f_PhysicsBodyHandle: i32,
    pub f_PhysicsShapeHandle: i32,
    pub f_SurfaceProperty: i32,
    pub f_TriangleIndex: i32,
    pub f_Tags: [u32; 16],
}
const _: () = assert!(core::mem::size_of::<S_PhysicsTrace_Result>() == 136);

/// NativeEngine.AnimVariant, 17 bytes (a union: raw bytes)
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_NativeEngine_AnimVariant { pub bytes: [u8; 17] }
const _: () = assert!(core::mem::size_of::<S_NativeEngine_AnimVariant>() == 17);

/// Sandbox.Sphere, 16 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Sandbox_Sphere {
    pub f_Center: S_Vector3,
    pub f_Radius: f32,
}
const _: () = assert!(core::mem::size_of::<S_Sandbox_Sphere>() == 16);

/// Capsule, 28 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Capsule {
    pub f_CenterA: S_Vector3,
    pub f_CenterB: S_Vector3,
    pub f_Radius: f32,
}
const _: () = assert!(core::mem::size_of::<S_Capsule>() == 28);

/// Sandbox.Network.SteamConnectionStats, 40 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Sandbox_Network_SteamConnectionStats {
    pub f_Ping: i32,
    pub f_InBytesPerSecond: f32,
    pub f_InPacketsPerSecond: f32,
    pub f_OutBytesPerSecond: f32,
    pub f_OutPacketsPerSecond: f32,
    pub f_SendRateBytesPerSecond: i32,
    pub f_ConnectionQuality: f32,
    pub f_ConnectionQualityRemote: f32,
    pub f_PendingReliable: i32,
    pub f_SentUnackedReliable: i32,
}
const _: () = assert!(core::mem::size_of::<S_Sandbox_Network_SteamConnectionStats>() == 40);

/// Sandbox.Network.HSteamListenSocket, 4 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Sandbox_Network_HSteamListenSocket {
    pub f_Id: u32,
}
const _: () = assert!(core::mem::size_of::<S_Sandbox_Network_HSteamListenSocket>() == 4);

/// Sandbox.Network.HSteamNetConnection, 4 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Sandbox_Network_HSteamNetConnection {
    pub f_Id: u32,
}
const _: () = assert!(core::mem::size_of::<S_Sandbox_Network_HSteamNetConnection>() == 4);

/// Sandbox.Network.HSteamNetPollGroup, 4 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Sandbox_Network_HSteamNetPollGroup {
    pub f_Id: u32,
}
const _: () = assert!(core::mem::size_of::<S_Sandbox_Network_HSteamNetPollGroup>() == 4);

/// Sandbox.Services.WorkshopProgress, 24 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_Sandbox_Services_WorkshopProgress {
    pub f__BytesProcessed_k__BackingField: u64,
    pub f__BytesTotal_k__BackingField: u64,
    pub f__Percent_k__BackingField: f32,
    pub f__Status_k__BackingField: i32,
}
const _: () = assert!(core::mem::size_of::<S_Sandbox_Services_WorkshopProgress>() == 24);

/// b2WorldId, 4 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2WorldId {
    pub f_index1: u16,
    pub f_generation: u16,
}
const _: () = assert!(core::mem::size_of::<S_b2WorldId>() == 4);

/// b2BodyId, 8 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2BodyId {
    pub f_index1: i32,
    pub f_world0: u16,
    pub f_generation: u16,
}
const _: () = assert!(core::mem::size_of::<S_b2BodyId>() == 8);

/// b2ShapeId, 8 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2ShapeId {
    pub f_index1: i32,
    pub f_world0: u16,
    pub f_generation: u16,
}
const _: () = assert!(core::mem::size_of::<S_b2ShapeId>() == 8);

/// b2ChainId, 8 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2ChainId {
    pub f_index1: i32,
    pub f_world0: u16,
    pub f_generation: u16,
}
const _: () = assert!(core::mem::size_of::<S_b2ChainId>() == 8);

/// b2JointId, 8 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2JointId {
    pub f_index1: i32,
    pub f_world0: u16,
    pub f_generation: u16,
}
const _: () = assert!(core::mem::size_of::<S_b2JointId>() == 8);

/// b2BodyEvents, 16 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2BodyEvents {
    pub f_moveEvents: usize,
    pub f_moveCount: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2BodyEvents>() == 16);

/// b2SensorEvents, 24 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2SensorEvents {
    pub f_beginEvents: usize,
    pub f_endEvents: usize,
    pub f_beginCount: i32,
    pub f_endCount: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2SensorEvents>() == 24);

/// b2ContactEvents, 40 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2ContactEvents {
    pub f_beginEvents: usize,
    pub f_endEvents: usize,
    pub f_hitEvents: usize,
    pub f_beginCount: i32,
    pub f_endCount: i32,
    pub f_hitCount: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2ContactEvents>() == 40);

/// b2JointEvents, 16 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2JointEvents {
    pub f_jointEvents: usize,
    pub f_count: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2JointEvents>() == 16);

/// b2TreeStats, 8 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2TreeStats {
    pub f_nodeVisits: i32,
    pub f_leafVisits: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2TreeStats>() == 8);

/// b2Vec2, 8 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2Vec2 {
    pub f_x: f32,
    pub f_y: f32,
}
const _: () = assert!(core::mem::size_of::<S_b2Vec2>() == 8);

/// b2RayResult, 40 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2RayResult {
    pub f_shapeId: S_b2ShapeId,
    pub f_point: S_b2Vec2,
    pub f_normal: S_b2Vec2,
    pub f_fraction: f32,
    pub f_nodeVisits: i32,
    pub f_leafVisits: i32,
    pub f_hit: u8,
}
const _: () = assert!(core::mem::size_of::<S_b2RayResult>() == 40);

/// b2Profile, 92 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2Profile {
    pub f_step: f32,
    pub f_pairs: f32,
    pub f_collide: f32,
    pub f_solve: f32,
    pub f_solverSetup: f32,
    pub f_constraints: f32,
    pub f_prepareConstraints: f32,
    pub f_integrateVelocities: f32,
    pub f_warmStart: f32,
    pub f_solveImpulses: f32,
    pub f_integratePositions: f32,
    pub f_relaxImpulses: f32,
    pub f_applyRestitution: f32,
    pub f_storeImpulses: f32,
    pub f_splitIslands: f32,
    pub f_transforms: f32,
    pub f_sensorHits: f32,
    pub f_jointEvents: f32,
    pub f_hitEvents: f32,
    pub f_refit: f32,
    pub f_bullets: f32,
    pub f_sleepIslands: f32,
    pub f_sensors: f32,
}
const _: () = assert!(core::mem::size_of::<S_b2Profile>() == 92);

/// b2Counters, 144 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2Counters {
    pub f_bodyCount: i32,
    pub f_shapeCount: i32,
    pub f_contactCount: i32,
    pub f_jointCount: i32,
    pub f_islandCount: i32,
    pub f_stackUsed: i32,
    pub f_staticTreeHeight: i32,
    pub f_treeHeight: i32,
    pub f_byteCount: i32,
    pub f_taskCount: i32,
    pub f_colorCount0: i32,
    pub f_colorCount1: i32,
    pub f_colorCount2: i32,
    pub f_colorCount3: i32,
    pub f_colorCount4: i32,
    pub f_colorCount5: i32,
    pub f_colorCount6: i32,
    pub f_colorCount7: i32,
    pub f_colorCount8: i32,
    pub f_colorCount9: i32,
    pub f_colorCount10: i32,
    pub f_colorCount11: i32,
    pub f_colorCount12: i32,
    pub f_colorCount13: i32,
    pub f_colorCount14: i32,
    pub f_colorCount15: i32,
    pub f_colorCount16: i32,
    pub f_colorCount17: i32,
    pub f_colorCount18: i32,
    pub f_colorCount19: i32,
    pub f_colorCount20: i32,
    pub f_colorCount21: i32,
    pub f_colorCount22: i32,
    pub f_colorCount23: i32,
    pub f_awakeContactCount: i32,
    pub f_recycledContactCount: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2Counters>() == 144);

/// b2Capacity, 20 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2Capacity {
    pub f_staticShapeCount: i32,
    pub f_dynamicShapeCount: i32,
    pub f_staticBodyCount: i32,
    pub f_dynamicBodyCount: i32,
    pub f_contactCount: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2Capacity>() == 20);

/// b2Rot, 8 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2Rot {
    pub f_c: f32,
    pub f_s: f32,
}
const _: () = assert!(core::mem::size_of::<S_b2Rot>() == 8);

/// b2Transform, 16 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2Transform {
    pub f_p: S_b2Vec2,
    pub f_q: S_b2Rot,
}
const _: () = assert!(core::mem::size_of::<S_b2Transform>() == 16);

/// b2MassData, 16 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2MassData {
    pub f_mass: f32,
    pub f_center: S_b2Vec2,
    pub f_rotationalInertia: f32,
}
const _: () = assert!(core::mem::size_of::<S_b2MassData>() == 16);

/// b2MotionLocks, 3 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2MotionLocks {
    pub f_linearX: u8,
    pub f_linearY: u8,
    pub f_angularZ: u8,
}
const _: () = assert!(core::mem::size_of::<S_b2MotionLocks>() == 3);

/// b2AABB, 16 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2AABB {
    pub f_lowerBound: S_b2Vec2,
    pub f_upperBound: S_b2Vec2,
}
const _: () = assert!(core::mem::size_of::<S_b2AABB>() == 16);

/// b2SurfaceMaterial, 32 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2SurfaceMaterial {
    pub f_friction: f32,
    pub f_restitution: f32,
    pub f_rollingResistance: f32,
    pub f_tangentSpeed: f32,
    pub f_userMaterialId: u64,
    pub f_customColor: u32,
}
const _: () = assert!(core::mem::size_of::<S_b2SurfaceMaterial>() == 32);

/// b2Filter, 24 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2Filter {
    pub f_categoryBits: u64,
    pub f_maskBits: u64,
    pub f_groupIndex: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2Filter>() == 24);

/// b2CastOutput, 28 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2CastOutput {
    pub f_normal: S_b2Vec2,
    pub f_point: S_b2Vec2,
    pub f_fraction: f32,
    pub f_iterations: i32,
    pub f_hit: u8,
}
const _: () = assert!(core::mem::size_of::<S_b2CastOutput>() == 28);

/// b2Circle, 12 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2Circle {
    pub f_center: S_b2Vec2,
    pub f_radius: f32,
}
const _: () = assert!(core::mem::size_of::<S_b2Circle>() == 12);

/// b2Segment, 16 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2Segment {
    pub f_point1: S_b2Vec2,
    pub f_point2: S_b2Vec2,
}
const _: () = assert!(core::mem::size_of::<S_b2Segment>() == 16);

/// b2ChainSegment, 36 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2ChainSegment {
    pub f_ghost1: S_b2Vec2,
    pub f_segment: S_b2Segment,
    pub f_ghost2: S_b2Vec2,
    pub f_chainId: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2ChainSegment>() == 36);

/// b2Capsule, 20 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2Capsule {
    pub f_center1: S_b2Vec2,
    pub f_center2: S_b2Vec2,
    pub f_radius: f32,
}
const _: () = assert!(core::mem::size_of::<S_b2Capsule>() == 20);

/// b2Polygon, 144 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2Polygon {
    pub f_v0: S_b2Vec2,
    pub f_v1: S_b2Vec2,
    pub f_v2: S_b2Vec2,
    pub f_v3: S_b2Vec2,
    pub f_v4: S_b2Vec2,
    pub f_v5: S_b2Vec2,
    pub f_v6: S_b2Vec2,
    pub f_v7: S_b2Vec2,
    pub f_n0: S_b2Vec2,
    pub f_n1: S_b2Vec2,
    pub f_n2: S_b2Vec2,
    pub f_n3: S_b2Vec2,
    pub f_n4: S_b2Vec2,
    pub f_n5: S_b2Vec2,
    pub f_n6: S_b2Vec2,
    pub f_n7: S_b2Vec2,
    pub f_centroid: S_b2Vec2,
    pub f_radius: f32,
    pub f_count: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2Polygon>() == 144);

/// b2ContactId, 12 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2ContactId {
    pub f_index1: i32,
    pub f_world0: u16,
    pub f_padding: i16,
    pub f_generation: u32,
}
const _: () = assert!(core::mem::size_of::<S_b2ContactId>() == 12);

/// b2ManifoldPoint, 52 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2ManifoldPoint {
    pub f_clipPoint: S_b2Vec2,
    pub f_anchorA: S_b2Vec2,
    pub f_anchorB: S_b2Vec2,
    pub f_separation: f32,
    pub f_baseSeparation: f32,
    pub f_normalImpulse: f32,
    pub f_tangentImpulse: f32,
    pub f_totalNormalImpulse: f32,
    pub f_normalVelocity: f32,
    pub f_id: u16,
    pub f_persisted: u8,
}
const _: () = assert!(core::mem::size_of::<S_b2ManifoldPoint>() == 52);

/// b2Manifold, 120 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2Manifold {
    pub f_normal: S_b2Vec2,
    pub f_rollingImpulse: f32,
    pub f_p0: S_b2ManifoldPoint,
    pub f_p1: S_b2ManifoldPoint,
    pub f_pointCount: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2Manifold>() == 120);

/// b2ContactData, 148 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2ContactData {
    pub f_contactId: S_b2ContactId,
    pub f_shapeIdA: S_b2ShapeId,
    pub f_shapeIdB: S_b2ShapeId,
    pub f_manifold: S_b2Manifold,
}
const _: () = assert!(core::mem::size_of::<S_b2ContactData>() == 148);

/// b2WorldDef, 112 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2WorldDef {
    pub f_gravity: S_b2Vec2,
    pub f_restitutionThreshold: f32,
    pub f_hitEventThreshold: f32,
    pub f_contactHertz: f32,
    pub f_contactDampingRatio: f32,
    pub f_contactSpeed: f32,
    pub f_maximumLinearSpeed: f32,
    pub f_frictionCallback: usize,
    pub f_restitutionCallback: usize,
    pub f_enableSleep: u8,
    pub f_enableContinuous: u8,
    pub f_enableContactSoftening: u8,
    pub f_workerCount: i32,
    pub f_enqueueTask: usize,
    pub f_finishTask: usize,
    pub f_userTaskContext: usize,
    pub f_userData: usize,
    pub f_capacity: S_b2Capacity,
    pub f_internalValue: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2WorldDef>() == 112);

/// b2BodyDef, 80 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2BodyDef {
    pub f_type: i32,
    pub f_position: S_b2Vec2,
    pub f_rotation: S_b2Rot,
    pub f_linearVelocity: S_b2Vec2,
    pub f_angularVelocity: f32,
    pub f_linearDamping: f32,
    pub f_angularDamping: f32,
    pub f_gravityScale: f32,
    pub f_sleepThreshold: f32,
    pub f_name: usize,
    pub f_userData: usize,
    pub f_motionLocks: S_b2MotionLocks,
    pub f_enableSleep: u8,
    pub f_isAwake: u8,
    pub f_isBullet: u8,
    pub f_isEnabled: u8,
    pub f_allowFastRotation: u8,
    pub f_internalValue: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2BodyDef>() == 80);

/// b2ShapeDef, 88 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2ShapeDef {
    pub f_userData: usize,
    pub f_material: S_b2SurfaceMaterial,
    pub f_density: f32,
    pub f_filter: S_b2Filter,
    pub f_enableCustomFiltering: u8,
    pub f_isSensor: u8,
    pub f_enableSensorEvents: u8,
    pub f_enableContactEvents: u8,
    pub f_enableHitEvents: u8,
    pub f_enablePreSolveEvents: u8,
    pub f_invokeContactCreation: u8,
    pub f_updateBodyMass: u8,
    pub f_internalValue: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2ShapeDef>() == 88);

/// b2ChainDef, 72 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2ChainDef {
    pub f_userData: usize,
    pub f_points: usize,
    pub f_count: i32,
    pub f_materials: usize,
    pub f_materialCount: i32,
    pub f_filter: S_b2Filter,
    pub f_isLoop: u8,
    pub f_enableSensorEvents: u8,
    pub f_internalValue: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2ChainDef>() == 72);

/// b2JointDef, 80 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2JointDef {
    pub f_userData: usize,
    pub f_bodyIdA: S_b2BodyId,
    pub f_bodyIdB: S_b2BodyId,
    pub f_localFrameA: S_b2Transform,
    pub f_localFrameB: S_b2Transform,
    pub f_forceThreshold: f32,
    pub f_torqueThreshold: f32,
    pub f_constraintHertz: f32,
    pub f_constraintDampingRatio: f32,
    pub f_drawScale: f32,
    pub f_collideConnected: u8,
}
const _: () = assert!(core::mem::size_of::<S_b2JointDef>() == 80);

/// b2DistanceJointDef, 136 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2DistanceJointDef {
    pub f_baseDef: S_b2JointDef,
    pub f_length: f32,
    pub f_enableSpring: u8,
    pub f_lowerSpringForce: f32,
    pub f_upperSpringForce: f32,
    pub f_hertz: f32,
    pub f_dampingRatio: f32,
    pub f_enableLimit: u8,
    pub f_minLength: f32,
    pub f_maxLength: f32,
    pub f_enableMotor: u8,
    pub f_maxMotorForce: f32,
    pub f_motorSpeed: f32,
    pub f_internalValue: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2DistanceJointDef>() == 136);

/// b2MotorJointDef, 128 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2MotorJointDef {
    pub f_baseDef: S_b2JointDef,
    pub f_linearVelocity: S_b2Vec2,
    pub f_maxVelocityForce: f32,
    pub f_angularVelocity: f32,
    pub f_maxVelocityTorque: f32,
    pub f_linearHertz: f32,
    pub f_linearDampingRatio: f32,
    pub f_maxSpringForce: f32,
    pub f_angularHertz: f32,
    pub f_angularDampingRatio: f32,
    pub f_maxSpringTorque: f32,
    pub f_internalValue: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2MotorJointDef>() == 128);

/// b2FilterJointDef, 88 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2FilterJointDef {
    pub f_baseDef: S_b2JointDef,
    pub f_internalValue: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2FilterJointDef>() == 88);

/// b2PrismaticJointDef, 128 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2PrismaticJointDef {
    pub f_baseDef: S_b2JointDef,
    pub f_enableSpring: u8,
    pub f_hertz: f32,
    pub f_dampingRatio: f32,
    pub f_targetTranslation: f32,
    pub f_enableLimit: u8,
    pub f_lowerTranslation: f32,
    pub f_upperTranslation: f32,
    pub f_enableMotor: u8,
    pub f_maxMotorForce: f32,
    pub f_motorSpeed: f32,
    pub f_internalValue: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2PrismaticJointDef>() == 128);

/// b2RevoluteJointDef, 128 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2RevoluteJointDef {
    pub f_baseDef: S_b2JointDef,
    pub f_targetAngle: f32,
    pub f_enableSpring: u8,
    pub f_hertz: f32,
    pub f_dampingRatio: f32,
    pub f_enableLimit: u8,
    pub f_lowerAngle: f32,
    pub f_upperAngle: f32,
    pub f_enableMotor: u8,
    pub f_maxMotorTorque: f32,
    pub f_motorSpeed: f32,
    pub f_internalValue: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2RevoluteJointDef>() == 128);

/// b2WeldJointDef, 104 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2WeldJointDef {
    pub f_baseDef: S_b2JointDef,
    pub f_linearHertz: f32,
    pub f_angularHertz: f32,
    pub f_linearDampingRatio: f32,
    pub f_angularDampingRatio: f32,
    pub f_internalValue: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2WeldJointDef>() == 104);

/// b2WheelJointDef, 120 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2WheelJointDef {
    pub f_baseDef: S_b2JointDef,
    pub f_enableSpring: u8,
    pub f_hertz: f32,
    pub f_dampingRatio: f32,
    pub f_enableLimit: u8,
    pub f_lowerTranslation: f32,
    pub f_upperTranslation: f32,
    pub f_enableMotor: u8,
    pub f_maxMotorTorque: f32,
    pub f_motorSpeed: f32,
    pub f_internalValue: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2WheelJointDef>() == 120);

/// b2ExplosionDef, 32 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2ExplosionDef {
    pub f_maskBits: u64,
    pub f_position: S_b2Vec2,
    pub f_radius: f32,
    pub f_falloff: f32,
    pub f_impulsePerLength: f32,
}
const _: () = assert!(core::mem::size_of::<S_b2ExplosionDef>() == 32);

/// b2QueryFilter, 16 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2QueryFilter {
    pub f_categoryBits: u64,
    pub f_maskBits: u64,
}
const _: () = assert!(core::mem::size_of::<S_b2QueryFilter>() == 16);

/// b2Hull, 68 bytes
#[repr(C)] #[derive(Clone, Copy)]
pub struct S_b2Hull {
    pub f_p0: S_b2Vec2,
    pub f_p1: S_b2Vec2,
    pub f_p2: S_b2Vec2,
    pub f_p3: S_b2Vec2,
    pub f_p4: S_b2Vec2,
    pub f_p5: S_b2Vec2,
    pub f_p6: S_b2Vec2,
    pub f_p7: S_b2Vec2,
    pub f_count: i32,
}
const _: () = assert!(core::mem::size_of::<S_b2Hull>() == 68);

unsafe extern "C" fn s1(_a0: i32, _a1: i32, _a2: i32, _a3: i32, _a4: usize, _a5: i32, _a6: usize, _a7: i32, _a8: usize, _a9: i32) -> usize { hit(1); unsafe { crate::impls::AudioDecoder_Open(_a0, _a1, _a2, _a3, _a4, _a5, _a6, _a7, _a8, _a9) } }
unsafe extern "C" fn s2(_a0: usize, _a1: i32) -> i32 { hit(2); unsafe { crate::impls::AudioDecoder_Seek(_a0, _a1) } }
unsafe extern "C" fn s3(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(3); unsafe { crate::impls::AudioDecoder_Read(_a0, _a1, _a2) } }
unsafe extern "C" fn s4(_a0: usize) { hit(4); unsafe { crate::impls::AudioDecoder_Dispose(_a0) } }
unsafe extern "C" fn s5() -> i32 { hit(5); unsafe { crate::impls::AudioNative_Initialize() } }
unsafe extern "C" fn s6() { hit(6); unsafe { crate::impls::AudioNative_Shutdown() } }
unsafe extern "C" fn s7(_a0: u32, _a1: i32) -> usize { hit(7); unsafe { crate::impls::AudioNative_Open(_a0, _a1) } }
unsafe extern "C" fn s8(_a0: usize) { hit(8); unsafe { crate::impls::AudioNative_Close(_a0) } }
unsafe extern "C" fn s9(_a0: usize) -> i32 { hit(9); unsafe { crate::impls::AudioNative_Resume(_a0) } }
unsafe extern "C" fn s10(_a0: usize) -> i32 { hit(10); unsafe { crate::impls::AudioNative_QueuedFrames(_a0) } }
unsafe extern "C" fn s11(_a0: usize, _a1: usize, _a2: i32) { hit(11); unsafe { crate::impls::AudioNative_Submit(_a0, _a1, _a2) } }
unsafe extern "C" fn s12(_a0: usize) { hit(12); unsafe { crate::impls::AudioNative_ClearBuffer(_a0) } }
unsafe extern "C" fn s13(_a0: usize) -> usize { hit(13); unsafe { crate::impls::AudioNative_GetDevices(_a0) } }
unsafe extern "C" fn s14(_a0: usize) { hit(14); unsafe { crate::impls::AudioNative_FreeDevices(_a0) } }
unsafe extern "C" fn s15(_a0: u32) -> S_Sandbox_InteropData { hit(15); unsafe { crate::impls::AudioNative_DeviceName(_a0) } }
unsafe extern "C" fn s16(_a0: usize) { hit(16);  }
unsafe extern "C" fn s17(_a0: usize) -> usize { hit(17); unsafe { crate::impls::AudioRead_Begin(_a0) } }
unsafe extern "C" fn s18(_a0: usize) -> i32 { hit(18); unsafe { crate::impls::AudioRead_IsComplete(_a0) } }
unsafe extern "C" fn s19(_a0: usize) -> i32 { hit(19); unsafe { crate::impls::AudioRead_Size(_a0) } }
unsafe extern "C" fn s20(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(20); unsafe { crate::impls::AudioRead_CopyTo(_a0, _a1, _a2) } }
unsafe extern "C" fn s21(_a0: usize) { hit(21); unsafe { crate::impls::AudioRead_Dispose(_a0) } }
unsafe extern "C" fn s22(_a0: usize) -> usize { hit(22); _a0 }
unsafe extern "C" fn s23(_a0: usize) -> usize { hit(23); _a0 }
unsafe extern "C" fn s24(_a0: usize) -> usize { hit(24); crate::anim2::builder::node(_a0, "CAimIKNode") }
unsafe extern "C" fn s25(_a0: usize) -> i16 { hit(25); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s26(_a0: usize, _a1: i16) { hit(26); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s27(_a0: usize) -> i16 { hit(27); crate::anim2::builder::get::<i16>(_a0, "m_targetNodeIdx") }
unsafe extern "C" fn s28(_a0: usize, _a1: i16) { hit(28); crate::anim2::builder::set(_a0, "m_targetNodeIdx", _a1) }
unsafe extern "C" fn s29(_a0: usize) -> usize { hit(29); _a0 }
unsafe extern "C" fn s30(_a0: usize) -> usize { hit(30); _a0 }
unsafe extern "C" fn s31(_a0: usize) -> usize { hit(31); crate::anim2::builder::node(_a0, "CAndNode") }
unsafe extern "C" fn s32(_a0: usize) -> usize { hit(32); crate::anim2::builder::part(_a0, "m_conditionNodeIndices") }
unsafe extern "C" fn s33(_a0: usize) -> usize { hit(33); unsafe { crate::impls::CAnimClipBuilder_Create(_a0) } }
unsafe extern "C" fn s34(_a0: usize) { hit(34); unsafe { crate::impls::CAnimClipBuilder_DeleteThis(_a0) } }
unsafe extern "C" fn s35(_a0: usize, _a1: usize, _a2: usize) -> i32 { hit(35); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s36(_a0: usize, _a1: usize, _a2: i32, _a3: usize) -> i32 { hit(36); unsafe { crate::impls::CAnimClipBuilder_AddFrame(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s37(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: i32) -> i32 { hit(37); unsafe { crate::impls::CAnimClipBuilder_AddFloatChannelTrack(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s38(_a0: usize, _a1: f32, _a2: usize) { hit(38); unsafe { crate::impls::CAnimClipBuilder_AddSyncEvent(_a0, _a1, _a2) } }
unsafe extern "C" fn s39(_a0: usize, _a1: f32, _a2: f32, _a3: usize, _a4: usize) { hit(39); unsafe { crate::impls::CAnimClipBuilder_AddManagedEvent(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s40(_a0: usize, _a1: usize, _a2: usize, _a3: f32, _a4: i32, _a5: i32, _a6: usize) -> usize { hit(40); unsafe { crate::impls::CAnimClipBuilder_CreateResource(_a0, _a1, _a2, _a3, _a4, _a5, _a6) } }
unsafe extern "C" fn s41(_a0: usize) { hit(41); unsafe { crate::impls::CnmClpRsrc_DestroyStrongHandle(_a0) } }
unsafe extern "C" fn s42(_a0: usize) -> i32 { hit(42); unsafe { crate::impls::CnmClpRsrc_IsStrongHandleValid(_a0) } }
unsafe extern "C" fn s43(_a0: usize) -> i32 { hit(43); unsafe { crate::impls::CnmClpRsrc_IsError(_a0) } }
unsafe extern "C" fn s44(_a0: usize) -> i32 { hit(44); unsafe { crate::impls::CnmClpRsrc_IsStrongHandleLoaded(_a0) } }
unsafe extern "C" fn s45(_a0: usize) -> usize { hit(45); unsafe { crate::impls::CnmClpRsrc_CopyStrongHandle(_a0) } }
unsafe extern "C" fn s46(_a0: usize) -> usize { hit(46); unsafe { crate::impls::CnmClpRsrc_GetBindingPtr(_a0) } }
unsafe extern "C" fn s47(_a0: usize) -> S_System_Guid { hit(47); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s48(_a0: usize) -> i32 { hit(48); unsafe { crate::impls::CnmClpRsrc_GetNumFrames(_a0) } }
unsafe extern "C" fn s49(_a0: usize) -> f32 { hit(49); unsafe { crate::impls::CnmClpRsrc_GetDuration(_a0) } }
unsafe extern "C" fn s50(_a0: usize) -> f32 { hit(50); unsafe { crate::impls::CnmClpRsrc_GetFPS(_a0) } }
unsafe extern "C" fn s51(_a0: usize) -> i32 { hit(51); unsafe { crate::impls::CnmClpRsrc_IsAdditive(_a0) } }
unsafe extern "C" fn s52(_a0: usize) -> i32 { hit(52); unsafe { crate::impls::CnmClpRsrc_GetNumTracks(_a0) } }
unsafe extern "C" fn s53(_a0: usize) -> i32 { hit(53); unsafe { crate::impls::CnmClpRsrc_GetNumSyncEvents(_a0) } }
unsafe extern "C" fn s54(_a0: usize) -> i32 { hit(54); unsafe { crate::impls::CnmClpRsrc_GetNumEvents(_a0) } }
unsafe extern "C" fn s55(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(55); unsafe { crate::impls::CnmClpRsrc_GetEventName(_a0, _a1) } }
unsafe extern "C" fn s56(_a0: usize, _a1: i32, _a2: usize, _a3: usize) -> usize { hit(56); unsafe { crate::impls::CnmClpRsrc_GetEventData(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s57(_a0: usize) -> S_Sandbox_InteropData { hit(57); unsafe { crate::impls::CnmClpRsrc_GetSkeletonName(_a0) } }
unsafe extern "C" fn s58(_a0: usize) -> usize { hit(58); unsafe { crate::impls::CnmClpRsrc_GetSkeleton(_a0) } }
unsafe extern "C" fn s59(_a0: usize) -> i32 { hit(59); unsafe { crate::impls::CnmClpRsrc_IsBound(_a0) } }
unsafe extern "C" fn s60(_a0: usize, _a1: f32, _a2: usize, _a3: usize, _a4: usize) -> i32 { hit(60); unsafe { crate::impls::CnmClpRsrc_GetFloatChannelValue(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s61(_a0: usize, _a1: f32, _a2: i32) -> S_Transform { hit(61); unsafe { crate::impls::CnmClpRsrc_GetBoneParentSpaceTransformS2(_a0, _a1, _a2) } }
unsafe extern "C" fn s62(_a0: usize, _a1: f32) -> S_Transform { hit(62); unsafe { crate::impls::CnmClpRsrc_GetRootMotionTransformS2(_a0, _a1) } }
unsafe extern "C" fn s63(_a0: usize) -> f32 { hit(63); unsafe { crate::impls::CnmClpRsrc_GetAverageLinearVelocity(_a0) } }
unsafe extern "C" fn s64(_a0: usize, _a1: S_Sandbox_StringToken) -> i32 { hit(64); unsafe { crate::impls::CnmGrph2Cntrllr_GetControlParameterIndex(_a0, _a1) } }
unsafe extern "C" fn s65(_a0: usize, _a1: i32) -> i64 { hit(65); unsafe { crate::impls::CnmGrph2Cntrllr_GetControlParameterType(_a0, _a1) } }
unsafe extern "C" fn s66(_a0: usize, _a1: i32) -> u32 { hit(66); unsafe { crate::impls::CnmGrph2Cntrllr_GetControlParameterIDHash(_a0, _a1) } }
unsafe extern "C" fn s67(_a0: usize, _a1: S_Sandbox_StringToken, _a2: f32) -> i32 { hit(67); unsafe { crate::impls::CnmGrph2Cntrllr_SetParamFloat(_a0, _a1, _a2) } }
unsafe extern "C" fn s68(_a0: usize, _a1: S_Sandbox_StringToken, _a2: i32) -> i32 { hit(68); unsafe { crate::impls::CnmGrph2Cntrllr_SetParamBool(_a0, _a1, _a2) } }
unsafe extern "C" fn s69(_a0: usize, _a1: S_Sandbox_StringToken, _a2: S_Sandbox_StringToken) -> i32 { hit(69); unsafe { crate::impls::CnmGrph2Cntrllr_SetParamID(_a0, _a1, _a2) } }
unsafe extern "C" fn s70(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) -> i32 { hit(70); unsafe { crate::impls::CnmGrph2Cntrllr_SetParamVector(_a0, _a1, _a2) } }
unsafe extern "C" fn s71(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize, _a3: i32, _a4: i32, _a5: S_Sandbox_StringToken) -> i32 { hit(71); unsafe { crate::impls::CnmGrph2Cntrllr_SetParamTarget(_a0, _a1, _a2, _a3, _a4, _a5) } }
unsafe extern "C" fn s72(_a0: usize, _a1: S_Sandbox_StringToken) -> f32 { hit(72); unsafe { crate::impls::CnmGrph2Cntrllr_GetParamFloat(_a0, _a1) } }
unsafe extern "C" fn s73(_a0: usize, _a1: S_Sandbox_StringToken) -> i32 { hit(73); unsafe { crate::impls::CnmGrph2Cntrllr_GetParamBool(_a0, _a1) } }
unsafe extern "C" fn s74(_a0: usize, _a1: S_Sandbox_StringToken) -> S_Vector3 { hit(74); unsafe { crate::impls::CnmGrph2Cntrllr_GetParamVector(_a0, _a1) } }
unsafe extern "C" fn s75(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) -> i32 { hit(75); unsafe { crate::impls::CnmGrph2Cntrllr_GetParamTarget(_a0, _a1, _a2) } }
unsafe extern "C" fn s76(_a0: usize) { hit(76); unsafe { crate::impls::CnmGrph2Cntrllr_ResetControlParameters(_a0) } }
unsafe extern "C" fn s77(_a0: usize, _a1: S_Sandbox_StringToken) -> i32 { hit(77); unsafe { crate::impls::CnmGrph2Cntrllr_ResetControlParameter(_a0, _a1) } }
unsafe extern "C" fn s78(_a0: usize, _a1: S_Sandbox_StringToken) -> i32 { hit(78); unsafe { crate::impls::CnmGrph2Cntrllr_IsTagActive(_a0, _a1) } }
unsafe extern "C" fn s79(_a0: usize, _a1: S_Sandbox_StringToken, _a2: S_Sandbox_StringToken, _a3: usize) -> i32 { hit(79); unsafe { crate::impls::CnmGrph2Cntrllr_GetFloatChannelValue(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s80(_a0: usize, _a1: S_Sandbox_StringToken) -> i32 { hit(80); unsafe { crate::impls::CnmGrph2Cntrllr_HasExternalGraphSlot(_a0, _a1) } }
unsafe extern "C" fn s81(_a0: usize, _a1: S_Sandbox_StringToken) -> i32 { hit(81); unsafe { crate::impls::CnmGrph2Cntrllr_IsExternalGraphSlotConnected(_a0, _a1) } }
unsafe extern "C" fn s82(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) -> i32 { hit(82); unsafe { crate::impls::CnmGrph2Cntrllr_ConnectExternalGraph(_a0, _a1, _a2) } }
unsafe extern "C" fn s83(_a0: usize, _a1: S_Sandbox_StringToken) -> i32 { hit(83); unsafe { crate::impls::CnmGrph2Cntrllr_DisconnectExternalGraph(_a0, _a1) } }
unsafe extern "C" fn s84(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize, _a3: usize, _a4: usize) -> i32 { hit(84); unsafe { crate::impls::CnmGrph2Cntrllr_GetExternalGraphTiming(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s85(_a0: usize, _a1: i32) -> i32 { hit(85); unsafe { crate::impls::CnmGrph2Cntrllr_IsGraphNodeActive(_a0, _a1) } }
unsafe extern "C" fn s86(_a0: usize, _a1: i32, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize, _a7: usize, _a8: usize, _a9: usize) -> i32 { hit(86); unsafe { crate::impls::CnmGrph2Cntrllr_GetNodeDebugInfo(_a0, _a1, _a2, _a3, _a4, _a5, _a6, _a7, _a8, _a9) } }
unsafe extern "C" fn s87(_a0: usize, _a1: i32, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize, _a7: usize, _a8: usize) -> i32 { hit(87); unsafe { crate::impls::CnmGrph2Cntrllr_GetNodeDebugValue(_a0, _a1, _a2, _a3, _a4, _a5, _a6, _a7, _a8) } }
unsafe extern "C" fn s88(_a0: usize, _a1: S_Sandbox_StringToken) -> S_Sandbox_InteropData { hit(88); unsafe { crate::impls::CnmGrph2Cntrllr_GetDebugIDName(_a0, _a1) } }
unsafe extern "C" fn s89(_a0: usize, _a1: i32, _a2: i32, _a3: usize, _a4: usize, _a5: usize) -> i32 { hit(89); unsafe { crate::impls::CnmGrph2Cntrllr_GetSyncTrackEvent(_a0, _a1, _a2, _a3, _a4, _a5) } }
unsafe extern "C" fn s90(_a0: usize, _a1: i32, _a2: usize, _a3: usize, _a4: usize, _a5: usize) -> i32 { hit(90); unsafe { crate::impls::CnmGrph2Cntrllr_GetStateMachineTransitionState(_a0, _a1, _a2, _a3, _a4, _a5) } }
unsafe extern "C" fn s91(_a0: usize, _a1: i32, _a2: usize) -> i32 { hit(91); unsafe { crate::impls::CnmGrph2Cntrllr_GetSelectorState(_a0, _a1, _a2) } }
unsafe extern "C" fn s92(_a0: usize, _a1: i32, _a2: usize) -> i32 { hit(92); unsafe { crate::impls::CnmGrph2Cntrllr_GetTransitionProgressPercentage(_a0, _a1, _a2) } }
unsafe extern "C" fn s93(_a0: usize, _a1: i32, _a2: usize, _a3: usize, _a4: usize) -> i32 { hit(93); unsafe { crate::impls::CnmGrph2Cntrllr_GetParameterizedBlendDebugInfo(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s94(_a0: usize, _a1: i32, _a2: usize) -> i32 { hit(94); unsafe { crate::impls::CnmGrph2Cntrllr_GetBlend2DParameter(_a0, _a1, _a2) } }
unsafe extern "C" fn s95(_a0: usize, _a1: i32, _a2: i32, _a3: usize) -> i32 { hit(95); unsafe { crate::impls::CnmGrph2Cntrllr_GetLayerWeight(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s96(_a0: usize, _a1: i32, _a2: usize) -> i32 { hit(96); unsafe { crate::impls::CnmGrph2Cntrllr_GetIKWeight(_a0, _a1, _a2) } }
unsafe extern "C" fn s97(_a0: usize, _a1: i32, _a2: usize) -> i32 { hit(97); unsafe { crate::impls::CnmGrph2Cntrllr_HasDebuggableGraphInstance(_a0, _a1, _a2) } }
unsafe extern "C" fn s98(_a0: usize) { hit(98);  }
unsafe extern "C" fn s99(_a0: usize) { hit(99);  }
unsafe extern "C" fn s100(_a0: usize) { hit(100);  }
unsafe extern "C" fn s101(_a0: usize) -> i32 { hit(101); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s102(_a0: usize) -> i32 { hit(102); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s103(_a0: usize) -> i32 { hit(103); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s104(_a0: usize) { hit(104);  }
unsafe extern "C" fn s105(_a0: usize) -> i32 { hit(105); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s106(_a0: usize, _a1: i32) -> i64 { hit(106); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s107(_a0: usize) -> i32 { hit(107); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s108(_a0: usize) -> i32 { hit(108); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s109(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> i32 { hit(109); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s110(_a0: usize, _a1: i32, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize, _a7: usize) -> i32 { hit(110); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s111(_a0: usize) -> S_Transform { hit(111); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s112(_a0: usize, _a1: S_Sandbox_StringToken) -> i32 { hit(112); unsafe { crate::impls::CnmGrph2Cntrllr_TriggerParamBool(_a0, _a1) } }
unsafe extern "C" fn s113(_a0: usize, _a1: S_Sandbox_StringToken) -> i32 { hit(113); unsafe { crate::impls::CnmGrph2Cntrllr_IsParamBoolTriggerPending(_a0, _a1) } }
unsafe extern "C" fn s114(_a0: usize) { hit(114); unsafe { crate::impls::CnmGrph2Rsrc_DestroyStrongHandle(_a0) } }
unsafe extern "C" fn s115(_a0: usize) -> i32 { hit(115); unsafe { crate::impls::CnmGrph2Rsrc_IsStrongHandleValid(_a0) } }
unsafe extern "C" fn s116(_a0: usize) -> i32 { hit(116); unsafe { crate::impls::CnmGrph2Rsrc_IsError(_a0) } }
unsafe extern "C" fn s117(_a0: usize) -> i32 { hit(117); unsafe { crate::impls::CnmGrph2Rsrc_IsStrongHandleLoaded(_a0) } }
unsafe extern "C" fn s118(_a0: usize) -> usize { hit(118); unsafe { crate::impls::CnmGrph2Rsrc_CopyStrongHandle(_a0) } }
unsafe extern "C" fn s119(_a0: usize) -> usize { hit(119); unsafe { crate::impls::CnmGrph2Rsrc_GetBindingPtr(_a0) } }
unsafe extern "C" fn s120(_a0: usize) -> S_System_Guid { hit(120); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s121(_a0: usize) -> i32 { hit(121); unsafe { crate::impls::CnmGrph2Rsrc_GetNumAnimationSlots(_a0) } }
unsafe extern "C" fn s122(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(122); unsafe { crate::impls::CnmGrph2Rsrc_GetAnimationSlotName(_a0, _a1) } }
unsafe extern "C" fn s123(_a0: usize) -> S_Sandbox_InteropData { hit(123); unsafe { crate::impls::CnmGrph2Rsrc_GetVariationID(_a0) } }
unsafe extern "C" fn s124(_a0: usize) -> S_Sandbox_InteropData { hit(124); unsafe { crate::impls::CnmGrph2Rsrc_GetModelName(_a0) } }
unsafe extern "C" fn s125(_a0: usize) -> i32 { hit(125); unsafe { crate::impls::CnmGrph2Rsrc_GetNumParameters(_a0) } }
unsafe extern "C" fn s126(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(126); unsafe { crate::impls::CnmGrph2Rsrc_GetParameterName(_a0, _a1) } }
unsafe extern "C" fn s127(_a0: usize, _a1: i32) -> i32 { hit(127); unsafe { crate::impls::CnmGrph2Rsrc_GetParameterType(_a0, _a1) } }
unsafe extern "C" fn s128(_a0: usize, _a1: i32) -> f32 { hit(128); unsafe { crate::impls::CnmGrph2Rsrc_GetParameterMin(_a0, _a1) } }
unsafe extern "C" fn s129(_a0: usize, _a1: i32) -> f32 { hit(129); unsafe { crate::impls::CnmGrph2Rsrc_GetParameterMax(_a0, _a1) } }
unsafe extern "C" fn s130(_a0: usize, _a1: i32) -> i32 { hit(130); unsafe { crate::impls::CnmGrph2Rsrc_GetParameterOptionCount(_a0, _a1) } }
unsafe extern "C" fn s131(_a0: usize, _a1: i32, _a2: i32) -> S_Sandbox_InteropData { hit(131); unsafe { crate::impls::CnmGrph2Rsrc_GetParameterOption(_a0, _a1, _a2) } }
unsafe extern "C" fn s132() -> usize { hit(132); unsafe { crate::impls::CnmSkltnBldr_Create() } }
unsafe extern "C" fn s133(_a0: usize) { hit(133); unsafe { crate::impls::CnmSkltnBldr_DeleteThis(_a0) } }
unsafe extern "C" fn s134(_a0: usize, _a1: usize, _a2: usize, _a3: usize) -> i32 { hit(134); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s135(_a0: usize, _a1: usize, _a2: i32, _a3: usize) { hit(135); unsafe { crate::impls::CnmSkltnBldr_AddBone(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s136(_a0: usize, _a1: usize) -> i32 { hit(136); unsafe { crate::impls::CnmSkltnBldr_AddFloatChannelSet(_a0, _a1) } }
unsafe extern "C" fn s137(_a0: usize, _a1: i32, _a2: usize) -> i32 { hit(137); unsafe { crate::impls::CnmSkltnBldr_AddFloatChannel(_a0, _a1, _a2) } }
unsafe extern "C" fn s138(_a0: usize, _a1: usize, _a2: usize, _a3: i32, _a4: f32) -> i32 { hit(138); unsafe { crate::impls::CnmSkltnBldr_AddBoneMask(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s139(_a0: usize, _a1: usize, _a2: i32, _a3: i32, _a4: usize) -> usize { hit(139); unsafe { crate::impls::CnmSkltnBldr_CreateResource(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s140(_a0: usize) { hit(140); unsafe { crate::impls::CnmSkltnRsrc_DestroyStrongHandle(_a0) } }
unsafe extern "C" fn s141(_a0: usize) -> i32 { hit(141); unsafe { crate::impls::CnmSkltnRsrc_IsStrongHandleValid(_a0) } }
unsafe extern "C" fn s142(_a0: usize) -> i32 { hit(142); unsafe { crate::impls::CnmSkltnRsrc_IsError(_a0) } }
unsafe extern "C" fn s143(_a0: usize) -> i32 { hit(143); unsafe { crate::impls::CnmSkltnRsrc_IsStrongHandleLoaded(_a0) } }
unsafe extern "C" fn s144(_a0: usize) -> usize { hit(144); unsafe { crate::impls::CnmSkltnRsrc_CopyStrongHandle(_a0) } }
unsafe extern "C" fn s145(_a0: usize) -> usize { hit(145); unsafe { crate::impls::CnmSkltnRsrc_GetBindingPtr(_a0) } }
unsafe extern "C" fn s146(_a0: usize) -> S_System_Guid { hit(146); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s147(_a0: usize) -> i32 { hit(147); unsafe { crate::impls::CnmSkltnRsrc_GetNumBones(_a0) } }
unsafe extern "C" fn s148(_a0: usize, _a1: usize, _a2: usize) -> i32 { hit(148); unsafe { crate::impls::CnmSkltnRsrc_HasFloatChannel(_a0, _a1, _a2) } }
unsafe extern "C" fn s149(_a0: usize) -> i32 { hit(149); unsafe { crate::impls::CnmSkltnRsrc_GetLowLODBoneCount(_a0) } }
unsafe extern "C" fn s150(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(150); unsafe { crate::impls::CnmSkltnRsrc_GetBoneName(_a0, _a1) } }
unsafe extern "C" fn s151(_a0: usize, _a1: i32) -> i32 { hit(151); unsafe { crate::impls::CnmSkltnRsrc_GetParentBoneIndex(_a0, _a1) } }
unsafe extern "C" fn s152(_a0: usize, _a1: i32) -> S_Transform { hit(152); unsafe { crate::impls::CnmSkltnRsrc_GetBoneParentSpaceTransformS2(_a0, _a1) } }
unsafe extern "C" fn s153(_a0: usize, _a1: i32) -> S_Transform { hit(153); unsafe { crate::impls::CnmSkltnRsrc_GetBoneModelSpaceTransformS2(_a0, _a1) } }
unsafe extern "C" fn s154(_a0: usize) -> i32 { hit(154); unsafe { crate::impls::CnmSkltnRsrc_IsPropSkeleton(_a0) } }
unsafe extern "C" fn s155(_a0: usize) -> i32 { hit(155); unsafe { crate::impls::CnmSkltnRsrc_HasSyntheticRootBone(_a0) } }
unsafe extern "C" fn s156(_a0: usize) -> i32 { hit(156); unsafe { crate::impls::CnmSkltnRsrc_GetNumSecondarySkeletons(_a0) } }
unsafe extern "C" fn s157(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(157); crate::trace::text(0) }
unsafe extern "C" fn s158(_a0: usize) -> i32 { hit(158); unsafe { crate::impls::CnmSkltnRsrc_GetNumMaskDefinitions(_a0) } }
unsafe extern "C" fn s159(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(159); unsafe { crate::impls::CnmSkltnRsrc_GetMaskDefinitionName(_a0, _a1) } }
unsafe extern "C" fn s160(_a0: usize) { hit(160);  }
unsafe extern "C" fn s161() -> usize { hit(161); crate::trace::object(161) }
unsafe extern "C" fn s162(_a0: usize) -> i32 { hit(162); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s163(_a0: usize, _a1: i32, _a2: usize, _a3: i32) { hit(163);  }
unsafe extern "C" fn s164(_a0: usize, _a1: i32, _a2: usize) { hit(164);  }
unsafe extern "C" fn s165(_a0: usize, _a1: i32, _a2: f32) { hit(165);  }
unsafe extern "C" fn s166(_a0: usize, _a1: i32, _a2: i32) { hit(166);  }
unsafe extern "C" fn s167(_a0: usize, _a1: i32, _a2: i32) { hit(167);  }
unsafe extern "C" fn s168(_a0: usize, _a1: i32, _a2: i32) { hit(168);  }
unsafe extern "C" fn s169(_a0: usize) -> usize { hit(169); _a0 }
unsafe extern "C" fn s170(_a0: usize) -> usize { hit(170); _a0 }
unsafe extern "C" fn s171(_a0: usize) -> usize { hit(171); crate::anim2::builder::node(_a0, "CAnimationPoseNode") }
unsafe extern "C" fn s172(_a0: usize) -> usize { hit(172); crate::anim2::builder::part(_a0, "m_inputTimeRemapRange") }
unsafe extern "C" fn s173(_a0: usize) -> i16 { hit(173); crate::anim2::builder::get::<i16>(_a0, "m_dataSlotIdx") }
unsafe extern "C" fn s174(_a0: usize, _a1: i16) { hit(174); crate::anim2::builder::set(_a0, "m_dataSlotIdx", _a1) }
unsafe extern "C" fn s175(_a0: usize) -> i16 { hit(175); crate::anim2::builder::get::<i16>(_a0, "m_poseTimeValueNodeIdx") }
unsafe extern "C" fn s176(_a0: usize, _a1: i16) { hit(176); crate::anim2::builder::set(_a0, "m_poseTimeValueNodeIdx", _a1) }
unsafe extern "C" fn s177(_a0: usize) -> i32 { hit(177); crate::anim2::builder::get::<i32>(_a0, "m_useFramesAsInput") }
unsafe extern "C" fn s178(_a0: usize, _a1: i32) { hit(178); crate::anim2::builder::set(_a0, "m_useFramesAsInput", _a1) }
unsafe extern "C" fn s179(_a0: usize) -> f32 { hit(179); crate::anim2::builder::get::<f32>(_a0, "m_userSpecifiedTime") }
unsafe extern "C" fn s180(_a0: usize, _a1: f32) { hit(180); crate::anim2::builder::set(_a0, "m_userSpecifiedTime", _a1) }
unsafe extern "C" fn s181(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(181); crate::trace::text(unsafe { crate::impls::CAttachment_GetInfluenceName(_a0, _a1) }) }
unsafe extern "C" fn s182(_a0: usize, _a1: i32) -> S_Vector3 { hit(182); unsafe { crate::impls::CAttachment_GetInfluenceOffset(_a0, _a1) } }
unsafe extern "C" fn s183(_a0: usize, _a1: i32) -> S_Rotation { hit(183); unsafe { crate::impls::CAttachment_GetInfluenceRotation(_a0, _a1) } }
unsafe extern "C" fn s184(_a0: usize) -> S_Sandbox_InteropData { hit(184); crate::trace::text(unsafe { crate::impls::Get__CAttachment_m_name(_a0) }) }
unsafe extern "C" fn s185(_a0: usize, _a1: usize) { hit(185);  }
unsafe extern "C" fn s186(_a0: usize) -> u8 { hit(186); unsafe { crate::impls::Get__CAttachment_m_nInfluences(_a0) } }
unsafe extern "C" fn s187(_a0: usize, _a1: u8) { hit(187); crate::state::set(_a0, 1, _a1) }
unsafe extern "C" fn s188(_a0: usize) -> i32 { hit(188); unsafe { crate::impls::Get__CAttachment_m_bIgnoreRotation(_a0) } }
unsafe extern "C" fn s189(_a0: usize, _a1: i32) { hit(189); crate::state::set(_a0, 2, _a1) }
unsafe extern "C" fn s190() -> usize { hit(190); unsafe { crate::impls::CBinauralEffect_Create() } }
unsafe extern "C" fn s191(_a0: usize) { hit(191); unsafe { crate::impls::CBinauralEffect_Dispose(_a0) } }
unsafe extern "C" fn s192(_a0: usize, _a1: usize, _a2: f32, _a3: i32, _a4: usize, _a5: usize) { hit(192); unsafe { crate::impls::CBinauralEffect_Apply(_a0, _a1, _a2, _a3, _a4, _a5) } }
unsafe extern "C" fn s193(_a0: usize) -> usize { hit(193); _a0 }
unsafe extern "C" fn s194(_a0: usize) -> usize { hit(194); _a0 }
unsafe extern "C" fn s195(_a0: usize) -> usize { hit(195); crate::anim2::builder::node(_a0, "CBlend1DNode") }
unsafe extern "C" fn s196(_a0: usize) -> usize { hit(196); crate::anim2::builder::part(_a0, "m_blendRanges") }
unsafe extern "C" fn s197(_a0: usize) -> usize { hit(197); crate::anim2::builder::part(_a0, "m_sourceNodeIndices") }
unsafe extern "C" fn s198(_a0: usize) -> i32 { hit(198); crate::anim2::builder::get::<i32>(_a0, "m_allowLooping") }
unsafe extern "C" fn s199(_a0: usize, _a1: i32) { hit(199); crate::anim2::builder::set(_a0, "m_allowLooping", _a1) }
unsafe extern "C" fn s200(_a0: usize) -> i16 { hit(200); crate::anim2::builder::get::<i16>(_a0, "m_parameterValueNodeIdx") }
unsafe extern "C" fn s201(_a0: usize, _a1: i16) { hit(201); crate::anim2::builder::set(_a0, "m_parameterValueNodeIdx", _a1) }
unsafe extern "C" fn s202(_a0: usize) -> usize { hit(202); _a0 }
unsafe extern "C" fn s203(_a0: usize) -> usize { hit(203); _a0 }
unsafe extern "C" fn s204(_a0: usize) -> usize { hit(204); crate::anim2::builder::node(_a0, "CBlend2DNode") }
unsafe extern "C" fn s205(_a0: usize) -> usize { hit(205); crate::anim2::builder::part(_a0, "m_hullIndices") }
unsafe extern "C" fn s206(_a0: usize) -> usize { hit(206); crate::anim2::builder::part(_a0, "m_indices") }
unsafe extern "C" fn s207(_a0: usize) -> usize { hit(207); crate::anim2::builder::part(_a0, "m_sourceNodeIndices") }
unsafe extern "C" fn s208(_a0: usize) -> usize { hit(208); crate::anim2::builder::part(_a0, "m_values") }
unsafe extern "C" fn s209(_a0: usize) -> i32 { hit(209); crate::anim2::builder::get::<i32>(_a0, "m_allowLooping") }
unsafe extern "C" fn s210(_a0: usize, _a1: i32) { hit(210); crate::anim2::builder::set(_a0, "m_allowLooping", _a1) }
unsafe extern "C" fn s211(_a0: usize) -> i16 { hit(211); crate::anim2::builder::get::<i16>(_a0, "m_inputParameterNodeIdx0") }
unsafe extern "C" fn s212(_a0: usize, _a1: i16) { hit(212); crate::anim2::builder::set(_a0, "m_inputParameterNodeIdx0", _a1) }
unsafe extern "C" fn s213(_a0: usize) -> i16 { hit(213); crate::anim2::builder::get::<i16>(_a0, "m_inputParameterNodeIdx1") }
unsafe extern "C" fn s214(_a0: usize, _a1: i16) { hit(214); crate::anim2::builder::set(_a0, "m_inputParameterNodeIdx1", _a1) }
unsafe extern "C" fn s215(_a0: usize) -> usize { hit(215); _a0 }
unsafe extern "C" fn s216(_a0: usize) -> usize { hit(216); _a0 }
unsafe extern "C" fn s217(_a0: usize) -> usize { hit(217); crate::anim2::builder::node(_a0, "CBoneMaskBlendNode") }
unsafe extern "C" fn s218(_a0: usize) -> i16 { hit(218); crate::anim2::builder::get::<i16>(_a0, "m_blendWeightValueNodeIdx") }
unsafe extern "C" fn s219(_a0: usize, _a1: i16) { hit(219); crate::anim2::builder::set(_a0, "m_blendWeightValueNodeIdx", _a1) }
unsafe extern "C" fn s220(_a0: usize) -> i16 { hit(220); crate::anim2::builder::get::<i16>(_a0, "m_sourceMaskNodeIdx") }
unsafe extern "C" fn s221(_a0: usize, _a1: i16) { hit(221); crate::anim2::builder::set(_a0, "m_sourceMaskNodeIdx", _a1) }
unsafe extern "C" fn s222(_a0: usize) -> i16 { hit(222); crate::anim2::builder::get::<i16>(_a0, "m_targetMaskNodeIdx") }
unsafe extern "C" fn s223(_a0: usize, _a1: i16) { hit(223); crate::anim2::builder::set(_a0, "m_targetMaskNodeIdx", _a1) }
unsafe extern "C" fn s224(_a0: usize) -> usize { hit(224); _a0 }
unsafe extern "C" fn s225(_a0: usize) -> usize { hit(225); _a0 }
unsafe extern "C" fn s226(_a0: usize) -> usize { hit(226); crate::anim2::builder::node(_a0, "CBoneMaskNode") }
unsafe extern "C" fn s227(_a0: usize, _a1: u32) { hit(227); crate::anim2::builder::set_id(_a0, "m_boneMaskID", _a1) }
unsafe extern "C" fn s228(_a0: usize) -> usize { hit(228); _a0 }
unsafe extern "C" fn s229(_a0: usize) -> usize { hit(229); _a0 }
unsafe extern "C" fn s230(_a0: usize) -> usize { hit(230); crate::anim2::builder::node(_a0, "CBoneMaskSelectorNode") }
unsafe extern "C" fn s231(_a0: usize) -> usize { hit(231); crate::anim2::builder::part(_a0, "m_maskNodeIndices") }
unsafe extern "C" fn s232(_a0: usize) -> usize { hit(232); crate::anim2::builder::part(_a0, "m_parameterValues") }
unsafe extern "C" fn s233(_a0: usize) -> f32 { hit(233); crate::anim2::builder::get::<f32>(_a0, "m_blendTime") }
unsafe extern "C" fn s234(_a0: usize, _a1: f32) { hit(234); crate::anim2::builder::set(_a0, "m_blendTime", _a1) }
unsafe extern "C" fn s235(_a0: usize) -> i16 { hit(235); crate::anim2::builder::get::<i16>(_a0, "m_defaultMaskNodeIdx") }
unsafe extern "C" fn s236(_a0: usize, _a1: i16) { hit(236); crate::anim2::builder::set(_a0, "m_defaultMaskNodeIdx", _a1) }
unsafe extern "C" fn s237(_a0: usize) -> i16 { hit(237); crate::anim2::builder::get::<i16>(_a0, "m_parameterValueNodeIdx") }
unsafe extern "C" fn s238(_a0: usize, _a1: i16) { hit(238); crate::anim2::builder::set(_a0, "m_parameterValueNodeIdx", _a1) }
unsafe extern "C" fn s239(_a0: usize) -> i32 { hit(239); crate::anim2::builder::get::<i32>(_a0, "m_switchDynamically") }
unsafe extern "C" fn s240(_a0: usize, _a1: i32) { hit(240); crate::anim2::builder::set(_a0, "m_switchDynamically", _a1) }
unsafe extern "C" fn s241(_a0: usize) -> usize { hit(241); _a0 }
unsafe extern "C" fn s242(_a0: usize) -> usize { hit(242); _a0 }
unsafe extern "C" fn s243(_a0: usize) -> usize { hit(243); crate::anim2::builder::node(_a0, "CBoneMaskSwitchNode") }
unsafe extern "C" fn s244(_a0: usize) -> f32 { hit(244); crate::anim2::builder::get::<f32>(_a0, "m_blendTime") }
unsafe extern "C" fn s245(_a0: usize, _a1: f32) { hit(245); crate::anim2::builder::set(_a0, "m_blendTime", _a1) }
unsafe extern "C" fn s246(_a0: usize) -> i16 { hit(246); crate::anim2::builder::get::<i16>(_a0, "m_falseMaskNodeIdx") }
unsafe extern "C" fn s247(_a0: usize, _a1: i16) { hit(247); crate::anim2::builder::set(_a0, "m_falseMaskNodeIdx", _a1) }
unsafe extern "C" fn s248(_a0: usize) -> i32 { hit(248); crate::anim2::builder::get::<i32>(_a0, "m_switchDynamically") }
unsafe extern "C" fn s249(_a0: usize, _a1: i32) { hit(249); crate::anim2::builder::set(_a0, "m_switchDynamically", _a1) }
unsafe extern "C" fn s250(_a0: usize) -> i16 { hit(250); crate::anim2::builder::get::<i16>(_a0, "m_switchValueNodeIdx") }
unsafe extern "C" fn s251(_a0: usize, _a1: i16) { hit(251); crate::anim2::builder::set(_a0, "m_switchValueNodeIdx", _a1) }
unsafe extern "C" fn s252(_a0: usize) -> i16 { hit(252); crate::anim2::builder::get::<i16>(_a0, "m_trueMaskNodeIdx") }
unsafe extern "C" fn s253(_a0: usize, _a1: i16) { hit(253); crate::anim2::builder::set(_a0, "m_trueMaskNodeIdx", _a1) }
unsafe extern "C" fn s254(_a0: usize, _a1: usize) { hit(254); unsafe { crate::impls::CBuilderHitBox_SetBoneName(_a0, _a1) } }
unsafe extern "C" fn s255(_a0: usize, _a1: usize) { hit(255); unsafe { crate::impls::CBuilderHitBox_SetSurface(_a0, _a1) } }
unsafe extern "C" fn s256(_a0: usize, _a1: usize) { hit(256); unsafe { crate::impls::CBuilderHitBox_AddTag(_a0, _a1) } }
unsafe extern "C" fn s257(_a0: usize, _a1: usize, _a2: usize) { hit(257); unsafe { crate::impls::CBuilderHitBox_SetBox(_a0, _a1, _a2) } }
unsafe extern "C" fn s258(_a0: usize, _a1: usize, _a2: f32) { hit(258); unsafe { crate::impls::CBuilderHitBox_SetSphere(_a0, _a1, _a2) } }
unsafe extern "C" fn s259(_a0: usize, _a1: usize, _a2: usize, _a3: f32) { hit(259); unsafe { crate::impls::CBuilderHitBox_SetCapsule(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s260(_a0: usize, _a1: usize, _a2: i32) { hit(260);  }
unsafe extern "C" fn s261(_a0: usize, _a1: usize) { hit(261);  }
unsafe extern "C" fn s262(_a0: usize, _a1: usize) { hit(262);  }
unsafe extern "C" fn s263(_a0: usize) -> usize { hit(263); _a0 }
unsafe extern "C" fn s264(_a0: usize) -> usize { hit(264); _a0 }
unsafe extern "C" fn s265(_a0: usize) -> usize { hit(265); crate::anim2::builder::node(_a0, "CCachedBoolNode") }
unsafe extern "C" fn s266(_a0: usize) -> i32 { hit(266); crate::anim2::builder::get::<i32>(_a0, "m_cacheOnInit") }
unsafe extern "C" fn s267(_a0: usize, _a1: i32) { hit(267); crate::anim2::builder::set(_a0, "m_cacheOnInit", _a1) }
unsafe extern "C" fn s268(_a0: usize) -> i16 { hit(268); crate::anim2::builder::get::<i16>(_a0, "m_sourceNodeIdx") }
unsafe extern "C" fn s269(_a0: usize, _a1: i16) { hit(269); crate::anim2::builder::set(_a0, "m_sourceNodeIdx", _a1) }
unsafe extern "C" fn s270(_a0: usize) -> usize { hit(270); _a0 }
unsafe extern "C" fn s271(_a0: usize) -> usize { hit(271); _a0 }
unsafe extern "C" fn s272(_a0: usize) -> usize { hit(272); crate::anim2::builder::node(_a0, "CCachedFloatNode") }
unsafe extern "C" fn s273(_a0: usize) -> i32 { hit(273); crate::anim2::builder::get::<i32>(_a0, "m_cacheOnInit") }
unsafe extern "C" fn s274(_a0: usize, _a1: i32) { hit(274); crate::anim2::builder::set(_a0, "m_cacheOnInit", _a1) }
unsafe extern "C" fn s275(_a0: usize) -> i16 { hit(275); crate::anim2::builder::get::<i16>(_a0, "m_sourceNodeIdx") }
unsafe extern "C" fn s276(_a0: usize, _a1: i16) { hit(276); crate::anim2::builder::set(_a0, "m_sourceNodeIdx", _a1) }
unsafe extern "C" fn s277(_a0: usize) -> usize { hit(277); _a0 }
unsafe extern "C" fn s278(_a0: usize) -> usize { hit(278); _a0 }
unsafe extern "C" fn s279(_a0: usize) -> usize { hit(279); crate::anim2::builder::node(_a0, "CCachedIDNode") }
unsafe extern "C" fn s280(_a0: usize) -> i32 { hit(280); crate::anim2::builder::get::<i32>(_a0, "m_cacheOnInit") }
unsafe extern "C" fn s281(_a0: usize, _a1: i32) { hit(281); crate::anim2::builder::set(_a0, "m_cacheOnInit", _a1) }
unsafe extern "C" fn s282(_a0: usize) -> i16 { hit(282); crate::anim2::builder::get::<i16>(_a0, "m_sourceNodeIdx") }
unsafe extern "C" fn s283(_a0: usize, _a1: i16) { hit(283); crate::anim2::builder::set(_a0, "m_sourceNodeIdx", _a1) }
unsafe extern "C" fn s284(_a0: usize) -> usize { hit(284); _a0 }
unsafe extern "C" fn s285(_a0: usize) -> usize { hit(285); _a0 }
unsafe extern "C" fn s286(_a0: usize) -> usize { hit(286); crate::anim2::builder::node(_a0, "CCachedTargetNode") }
unsafe extern "C" fn s287(_a0: usize) -> i32 { hit(287); crate::anim2::builder::get::<i32>(_a0, "m_cacheOnInit") }
unsafe extern "C" fn s288(_a0: usize, _a1: i32) { hit(288); crate::anim2::builder::set(_a0, "m_cacheOnInit", _a1) }
unsafe extern "C" fn s289(_a0: usize) -> i16 { hit(289); crate::anim2::builder::get::<i16>(_a0, "m_sourceNodeIdx") }
unsafe extern "C" fn s290(_a0: usize, _a1: i16) { hit(290); crate::anim2::builder::set(_a0, "m_sourceNodeIdx", _a1) }
unsafe extern "C" fn s291(_a0: usize) -> usize { hit(291); _a0 }
unsafe extern "C" fn s292(_a0: usize) -> usize { hit(292); _a0 }
unsafe extern "C" fn s293(_a0: usize) -> usize { hit(293); crate::anim2::builder::node(_a0, "CCachedVectorNode") }
unsafe extern "C" fn s294(_a0: usize) -> i32 { hit(294); crate::anim2::builder::get::<i32>(_a0, "m_cacheOnInit") }
unsafe extern "C" fn s295(_a0: usize, _a1: i32) { hit(295); crate::anim2::builder::set(_a0, "m_cacheOnInit", _a1) }
unsafe extern "C" fn s296(_a0: usize) -> i16 { hit(296); crate::anim2::builder::get::<i16>(_a0, "m_sourceNodeIdx") }
unsafe extern "C" fn s297(_a0: usize, _a1: i16) { hit(297); crate::anim2::builder::set(_a0, "m_sourceNodeIdx", _a1) }
unsafe extern "C" fn s298(_a0: usize) -> usize { hit(298); _a0 }
unsafe extern "C" fn s299(_a0: usize) -> usize { hit(299); _a0 }
unsafe extern "C" fn s300(_a0: usize) -> usize { hit(300); crate::anim2::builder::node(_a0, "CClipNode") }
unsafe extern "C" fn s301(_a0: usize) -> usize { hit(301); crate::anim2::builder::part(_a0, "m_graphEvents") }
unsafe extern "C" fn s302(_a0: usize) -> i32 { hit(302); crate::anim2::builder::get::<i32>(_a0, "m_allowLooping") }
unsafe extern "C" fn s303(_a0: usize, _a1: i32) { hit(303); crate::anim2::builder::set(_a0, "m_allowLooping", _a1) }
unsafe extern "C" fn s304(_a0: usize) -> i16 { hit(304); crate::anim2::builder::get::<i16>(_a0, "m_dataSlotIdx") }
unsafe extern "C" fn s305(_a0: usize, _a1: i16) { hit(305); crate::anim2::builder::set(_a0, "m_dataSlotIdx", _a1) }
unsafe extern "C" fn s306(_a0: usize) -> i16 { hit(306); crate::anim2::builder::get::<i16>(_a0, "m_playInReverseValueNodeIdx") }
unsafe extern "C" fn s307(_a0: usize, _a1: i16) { hit(307); crate::anim2::builder::set(_a0, "m_playInReverseValueNodeIdx", _a1) }
unsafe extern "C" fn s308(_a0: usize) -> i16 { hit(308); crate::anim2::builder::get::<i16>(_a0, "m_resetTimeValueNodeIdx") }
unsafe extern "C" fn s309(_a0: usize, _a1: i16) { hit(309); crate::anim2::builder::set(_a0, "m_resetTimeValueNodeIdx", _a1) }
unsafe extern "C" fn s310(_a0: usize) -> i32 { hit(310); crate::anim2::builder::get::<i32>(_a0, "m_sampleRootMotion") }
unsafe extern "C" fn s311(_a0: usize, _a1: i32) { hit(311); crate::anim2::builder::set(_a0, "m_sampleRootMotion", _a1) }
unsafe extern "C" fn s312(_a0: usize) -> f32 { hit(312); crate::anim2::builder::get::<f32>(_a0, "m_speedMultiplier") }
unsafe extern "C" fn s313(_a0: usize, _a1: f32) { hit(313); crate::anim2::builder::set(_a0, "m_speedMultiplier", _a1) }
unsafe extern "C" fn s314(_a0: usize) -> i32 { hit(314); crate::anim2::builder::get::<i32>(_a0, "m_startSyncEventOffset") }
unsafe extern "C" fn s315(_a0: usize, _a1: i32) { hit(315); crate::anim2::builder::set(_a0, "m_startSyncEventOffset", _a1) }
unsafe extern "C" fn s316(_a0: usize) -> usize { hit(316); _a0 }
unsafe extern "C" fn s317(_a0: usize) -> usize { hit(317); _a0 }
unsafe extern "C" fn s318(_a0: usize) -> usize { hit(318); crate::anim2::builder::node(_a0, "CClipSelectorNode") }
unsafe extern "C" fn s319(_a0: usize) -> usize { hit(319); crate::anim2::builder::part(_a0, "m_conditionNodeIndices") }
unsafe extern "C" fn s320(_a0: usize) -> usize { hit(320); crate::anim2::builder::part(_a0, "m_optionNodeIndices") }
unsafe extern "C" fn s321(_a0: usize) -> usize { hit(321); _a0 }
unsafe extern "C" fn s322(_a0: usize) -> usize { hit(322); _a0 }
unsafe extern "C" fn s323(_a0: usize) -> usize { hit(323); crate::anim2::builder::node(_a0, "CConstBoolNode") }
unsafe extern "C" fn s324(_a0: usize) -> i32 { hit(324); crate::anim2::builder::get::<i32>(_a0, "m_value") }
unsafe extern "C" fn s325(_a0: usize, _a1: i32) { hit(325); crate::anim2::builder::set(_a0, "m_value", _a1) }
unsafe extern "C" fn s326(_a0: usize) -> usize { hit(326); _a0 }
unsafe extern "C" fn s327(_a0: usize) -> usize { hit(327); _a0 }
unsafe extern "C" fn s328(_a0: usize) -> usize { hit(328); crate::anim2::builder::node(_a0, "CConstFloatNode") }
unsafe extern "C" fn s329(_a0: usize) -> f32 { hit(329); crate::anim2::builder::get::<f32>(_a0, "m_value") }
unsafe extern "C" fn s330(_a0: usize, _a1: f32) { hit(330); crate::anim2::builder::set(_a0, "m_value", _a1) }
unsafe extern "C" fn s331(_a0: usize) -> usize { hit(331); _a0 }
unsafe extern "C" fn s332(_a0: usize) -> usize { hit(332); _a0 }
unsafe extern "C" fn s333(_a0: usize) -> usize { hit(333); crate::anim2::builder::node(_a0, "CConstIDNode") }
unsafe extern "C" fn s334(_a0: usize, _a1: u32) { hit(334); crate::anim2::builder::set_id(_a0, "m_value", _a1) }
unsafe extern "C" fn s335(_a0: usize) -> usize { hit(335); _a0 }
unsafe extern "C" fn s336(_a0: usize) -> usize { hit(336); _a0 }
unsafe extern "C" fn s337(_a0: usize) -> usize { hit(337); crate::anim2::builder::node(_a0, "CConstTargetNode") }
unsafe extern "C" fn s338(_a0: usize, _a1: u32) { hit(338); crate::anim2::builder::set_id(_a0, "m_boneID", _a1) }
unsafe extern "C" fn s339(_a0: usize) -> i32 { hit(339); crate::anim2::builder::get::<i32>(_a0, "m_isBoneTarget") }
unsafe extern "C" fn s340(_a0: usize, _a1: i32) { hit(340); crate::anim2::builder::set(_a0, "m_isBoneTarget", _a1) }
unsafe extern "C" fn s341(_a0: usize) -> i32 { hit(341); crate::anim2::builder::get::<i32>(_a0, "m_isSet") }
unsafe extern "C" fn s342(_a0: usize, _a1: i32) { hit(342); crate::anim2::builder::set(_a0, "m_isSet", _a1) }
unsafe extern "C" fn s343(_a0: usize) -> S_Rotation { hit(343); crate::anim2::builder::get::<S_Rotation>(_a0, "m_rotation") }
unsafe extern "C" fn s344(_a0: usize, _a1: usize) { hit(344); unsafe { crate::anim2::builder::set_from::<S_Rotation>(_a0, "m_rotation", _a1) } }
unsafe extern "C" fn s345(_a0: usize) -> S_Vector3 { hit(345); crate::anim2::builder::get::<S_Vector3>(_a0, "m_translation") }
unsafe extern "C" fn s346(_a0: usize, _a1: usize) { hit(346); unsafe { crate::anim2::builder::set_from::<S_Vector3>(_a0, "m_translation", _a1) } }
unsafe extern "C" fn s347(_a0: usize) -> usize { hit(347); _a0 }
unsafe extern "C" fn s348(_a0: usize) -> usize { hit(348); _a0 }
unsafe extern "C" fn s349(_a0: usize) -> usize { hit(349); crate::anim2::builder::node(_a0, "CConstVectorNode") }
unsafe extern "C" fn s350(_a0: usize) -> S_Vector3 { hit(350); crate::anim2::builder::get::<S_Vector3>(_a0, "m_value") }
unsafe extern "C" fn s351(_a0: usize, _a1: usize) { hit(351); unsafe { crate::anim2::builder::set_from::<S_Vector3>(_a0, "m_value", _a1) } }
unsafe extern "C" fn s352(_a0: usize) -> usize { hit(352); _a0 }
unsafe extern "C" fn s353(_a0: usize) -> usize { hit(353); _a0 }
unsafe extern "C" fn s354(_a0: usize) -> usize { hit(354); crate::anim2::builder::node(_a0, "CControlParameterBoolNode") }
unsafe extern "C" fn s355(_a0: usize) -> i32 { hit(355); crate::anim2::builder::get::<i32>(_a0, "m_defaultValue") }
unsafe extern "C" fn s356(_a0: usize, _a1: i32) { hit(356); crate::anim2::builder::set(_a0, "m_defaultValue", _a1) }
unsafe extern "C" fn s357(_a0: usize) -> usize { hit(357); _a0 }
unsafe extern "C" fn s358(_a0: usize) -> usize { hit(358); _a0 }
unsafe extern "C" fn s359(_a0: usize) -> usize { hit(359); crate::anim2::builder::node(_a0, "CControlParameterFloatNode") }
unsafe extern "C" fn s360(_a0: usize) -> f32 { hit(360); crate::anim2::builder::get::<f32>(_a0, "m_defaultValue") }
unsafe extern "C" fn s361(_a0: usize, _a1: f32) { hit(361); crate::anim2::builder::set(_a0, "m_defaultValue", _a1) }
unsafe extern "C" fn s362(_a0: usize) -> usize { hit(362); _a0 }
unsafe extern "C" fn s363(_a0: usize) -> usize { hit(363); _a0 }
unsafe extern "C" fn s364(_a0: usize) -> usize { hit(364); crate::anim2::builder::node(_a0, "CControlParameterIDNode") }
unsafe extern "C" fn s365(_a0: usize, _a1: u32) { hit(365); crate::anim2::builder::set_id(_a0, "m_defaultValue", _a1) }
unsafe extern "C" fn s366(_a0: usize) -> usize { hit(366); _a0 }
unsafe extern "C" fn s367(_a0: usize) -> usize { hit(367); _a0 }
unsafe extern "C" fn s368(_a0: usize) -> usize { hit(368); crate::anim2::builder::node(_a0, "CControlParameterTargetNode") }
unsafe extern "C" fn s369(_a0: usize) -> usize { hit(369); _a0 }
unsafe extern "C" fn s370(_a0: usize) -> usize { hit(370); _a0 }
unsafe extern "C" fn s371(_a0: usize) -> usize { hit(371); crate::anim2::builder::node(_a0, "CControlParameterVectorNode") }
unsafe extern "C" fn s372(_a0: usize) -> S_Vector3 { hit(372); crate::anim2::builder::get::<S_Vector3>(_a0, "m_defaultValue") }
unsafe extern "C" fn s373(_a0: usize, _a1: usize) { hit(373); unsafe { crate::anim2::builder::set_from::<S_Vector3>(_a0, "m_defaultValue", _a1) } }
unsafe extern "C" fn s374(_a0: usize) -> usize { hit(374); _a0 }
unsafe extern "C" fn s375(_a0: usize) -> usize { hit(375); _a0 }
unsafe extern "C" fn s376(_a0: usize) -> usize { hit(376); crate::anim2::builder::node(_a0, "CCurrentSyncEventIDNode") }
unsafe extern "C" fn s377(_a0: usize) -> i16 { hit(377); crate::anim2::builder::get::<i16>(_a0, "m_sourceStateNodeIdx") }
unsafe extern "C" fn s378(_a0: usize, _a1: i16) { hit(378); crate::anim2::builder::set(_a0, "m_sourceStateNodeIdx", _a1) }
unsafe extern "C" fn s379(_a0: usize) -> usize { hit(379); _a0 }
unsafe extern "C" fn s380(_a0: usize) -> usize { hit(380); _a0 }
unsafe extern "C" fn s381(_a0: usize) -> usize { hit(381); crate::anim2::builder::node(_a0, "CCurrentSyncEventNode") }
unsafe extern "C" fn s382(_a0: usize, _a1: i32) { hit(382); crate::anim2::builder::set(_a0, "m_infoType", _a1) }
unsafe extern "C" fn s383(_a0: usize) -> i16 { hit(383); crate::anim2::builder::get::<i16>(_a0, "m_sourceStateNodeIdx") }
unsafe extern "C" fn s384(_a0: usize, _a1: i16) { hit(384); crate::anim2::builder::set(_a0, "m_sourceStateNodeIdx", _a1) }
unsafe extern "C" fn s385() -> usize { hit(385); unsafe { crate::impls::CDirectEffect_Create() } }
unsafe extern "C" fn s386(_a0: usize) { hit(386); unsafe { crate::impls::CDirectEffect_Dispose(_a0) } }
unsafe extern "C" fn s387(_a0: usize, _a1: f32, _a2: f32, _a3: f32, _a4: f32, _a5: f32, _a6: f32, _a7: f32, _a8: f32, _a9: usize, _a10: usize) { hit(387); unsafe { crate::impls::CDirectEffect_Apply(_a0, _a1, _a2, _a3, _a4, _a5, _a6, _a7, _a8, _a9, _a10) } }
unsafe extern "C" fn s388(_a0: usize) -> usize { hit(388); _a0 }
unsafe extern "C" fn s389(_a0: usize) -> usize { hit(389); _a0 }
unsafe extern "C" fn s390(_a0: usize) -> usize { hit(390); crate::anim2::builder::node(_a0, "CDurationScaleNode") }
unsafe extern "C" fn s391(_a0: usize) -> i16 { hit(391); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s392(_a0: usize, _a1: i16) { hit(392); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s393(_a0: usize) -> f32 { hit(393); crate::anim2::builder::get::<f32>(_a0, "m_defaultInputValue") }
unsafe extern "C" fn s394(_a0: usize, _a1: f32) { hit(394); crate::anim2::builder::set(_a0, "m_defaultInputValue", _a1) }
unsafe extern "C" fn s395(_a0: usize) -> i16 { hit(395); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s396(_a0: usize, _a1: i16) { hit(396); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s397(_a0: usize) -> usize { hit(397); _a0 }
unsafe extern "C" fn s398(_a0: usize) -> usize { hit(398); _a0 }
unsafe extern "C" fn s399(_a0: usize) -> usize { hit(399); crate::anim2::builder::node(_a0, "CExternalPoseNode") }
unsafe extern "C" fn s400(_a0: usize) -> usize { hit(400); _a0 }
unsafe extern "C" fn s401(_a0: usize) -> usize { hit(401); _a0 }
unsafe extern "C" fn s402(_a0: usize) -> usize { hit(402); crate::anim2::builder::node(_a0, "CFixedWeightBoneMaskNode") }
unsafe extern "C" fn s403(_a0: usize) -> f32 { hit(403); crate::anim2::builder::get::<f32>(_a0, "m_boneWeight") }
unsafe extern "C" fn s404(_a0: usize, _a1: f32) { hit(404); crate::anim2::builder::set(_a0, "m_boneWeight", _a1) }
unsafe extern "C" fn s405(_a0: usize) -> usize { hit(405); _a0 }
unsafe extern "C" fn s406(_a0: usize) -> usize { hit(406); _a0 }
unsafe extern "C" fn s407(_a0: usize) -> usize { hit(407); crate::anim2::builder::node(_a0, "CFloatAngleMathNode") }
unsafe extern "C" fn s408(_a0: usize, _a1: i32) { hit(408); crate::anim2::builder::set(_a0, "m_operation", _a1) }
unsafe extern "C" fn s409(_a0: usize) -> i16 { hit(409); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s410(_a0: usize, _a1: i16) { hit(410); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s411(_a0: usize) -> usize { hit(411); _a0 }
unsafe extern "C" fn s412(_a0: usize) -> usize { hit(412); _a0 }
unsafe extern "C" fn s413(_a0: usize) -> usize { hit(413); crate::anim2::builder::node(_a0, "CFloatClampNode") }
unsafe extern "C" fn s414(_a0: usize) -> f32 { hit(414); crate::anim2::builder::get::<f32>(_a0, "m_clampMax") }
unsafe extern "C" fn s415(_a0: usize, _a1: f32) { hit(415); crate::anim2::builder::set(_a0, "m_clampMax", _a1) }
unsafe extern "C" fn s416(_a0: usize) -> f32 { hit(416); crate::anim2::builder::get::<f32>(_a0, "m_clampMin") }
unsafe extern "C" fn s417(_a0: usize, _a1: f32) { hit(417); crate::anim2::builder::set(_a0, "m_clampMin", _a1) }
unsafe extern "C" fn s418(_a0: usize) -> i16 { hit(418); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s419(_a0: usize, _a1: i16) { hit(419); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s420(_a0: usize) -> usize { hit(420); _a0 }
unsafe extern "C" fn s421(_a0: usize) -> usize { hit(421); _a0 }
unsafe extern "C" fn s422(_a0: usize) -> usize { hit(422); crate::anim2::builder::node(_a0, "CFloatComparisonNode") }
unsafe extern "C" fn s423(_a0: usize, _a1: i32) { hit(423); crate::anim2::builder::set(_a0, "m_comparison", _a1) }
unsafe extern "C" fn s424(_a0: usize) -> i16 { hit(424); crate::anim2::builder::get::<i16>(_a0, "m_comparandValueNodeIdx") }
unsafe extern "C" fn s425(_a0: usize, _a1: i16) { hit(425); crate::anim2::builder::set(_a0, "m_comparandValueNodeIdx", _a1) }
unsafe extern "C" fn s426(_a0: usize) -> f32 { hit(426); crate::anim2::builder::get::<f32>(_a0, "m_comparisonValue") }
unsafe extern "C" fn s427(_a0: usize, _a1: f32) { hit(427); crate::anim2::builder::set(_a0, "m_comparisonValue", _a1) }
unsafe extern "C" fn s428(_a0: usize) -> f32 { hit(428); crate::anim2::builder::get::<f32>(_a0, "m_epsilon") }
unsafe extern "C" fn s429(_a0: usize, _a1: f32) { hit(429); crate::anim2::builder::set(_a0, "m_epsilon", _a1) }
unsafe extern "C" fn s430(_a0: usize) -> i16 { hit(430); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s431(_a0: usize, _a1: i16) { hit(431); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s432(_a0: usize) -> usize { hit(432); _a0 }
unsafe extern "C" fn s433(_a0: usize) -> usize { hit(433); _a0 }
unsafe extern "C" fn s434(_a0: usize) -> usize { hit(434); crate::anim2::builder::node(_a0, "CFloatCurveEventNode") }
unsafe extern "C" fn s435(_a0: usize, _a1: u32) { hit(435); crate::anim2::builder::set_id(_a0, "m_matchEventID", _a1) }
unsafe extern "C" fn s436(_a0: usize, _a1: u32) { hit(436); crate::anim2::builder::set(_a0, "m_rules", _a1) }
unsafe extern "C" fn s437(_a0: usize) -> f32 { hit(437); crate::anim2::builder::get::<f32>(_a0, "m_defaultValue") }
unsafe extern "C" fn s438(_a0: usize, _a1: f32) { hit(438); crate::anim2::builder::set(_a0, "m_defaultValue", _a1) }
unsafe extern "C" fn s439(_a0: usize) -> i16 { hit(439); crate::anim2::builder::get::<i16>(_a0, "m_defaultValueNodeIdx") }
unsafe extern "C" fn s440(_a0: usize, _a1: i16) { hit(440); crate::anim2::builder::set(_a0, "m_defaultValueNodeIdx", _a1) }
unsafe extern "C" fn s441(_a0: usize) -> usize { hit(441); _a0 }
unsafe extern "C" fn s442(_a0: usize) -> usize { hit(442); _a0 }
unsafe extern "C" fn s443(_a0: usize) -> usize { hit(443); crate::anim2::builder::node(_a0, "CFloatCurveNode") }
unsafe extern "C" fn s444(_a0: usize) -> usize { hit(444); crate::anim2::builder::part(_a0, "m_curve") }
unsafe extern "C" fn s445(_a0: usize) -> i16 { hit(445); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s446(_a0: usize, _a1: i16) { hit(446); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s447(_a0: usize) -> usize { hit(447); _a0 }
unsafe extern "C" fn s448(_a0: usize) -> usize { hit(448); _a0 }
unsafe extern "C" fn s449(_a0: usize) -> usize { hit(449); crate::anim2::builder::node(_a0, "CFloatEaseNode") }
unsafe extern "C" fn s450(_a0: usize, _a1: i32) { hit(450); crate::anim2::builder::set(_a0, "m_easingOp", _a1) }
unsafe extern "C" fn s451(_a0: usize) -> f32 { hit(451); crate::anim2::builder::get::<f32>(_a0, "m_easeTime") }
unsafe extern "C" fn s452(_a0: usize, _a1: f32) { hit(452); crate::anim2::builder::set(_a0, "m_easeTime", _a1) }
unsafe extern "C" fn s453(_a0: usize) -> i16 { hit(453); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s454(_a0: usize, _a1: i16) { hit(454); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s455(_a0: usize) -> f32 { hit(455); crate::anim2::builder::get::<f32>(_a0, "m_startValue") }
unsafe extern "C" fn s456(_a0: usize, _a1: f32) { hit(456); crate::anim2::builder::set(_a0, "m_startValue", _a1) }
unsafe extern "C" fn s457(_a0: usize) -> i32 { hit(457); crate::anim2::builder::get::<i32>(_a0, "m_useStartValue") }
unsafe extern "C" fn s458(_a0: usize, _a1: i32) { hit(458); crate::anim2::builder::set(_a0, "m_useStartValue", _a1) }
unsafe extern "C" fn s459(_a0: usize) -> usize { hit(459); _a0 }
unsafe extern "C" fn s460(_a0: usize) -> usize { hit(460); _a0 }
unsafe extern "C" fn s461(_a0: usize) -> usize { hit(461); crate::anim2::builder::node(_a0, "CFloatMathNode") }
unsafe extern "C" fn s462(_a0: usize, _a1: i32) { hit(462); crate::anim2::builder::set(_a0, "m_operator", _a1) }
unsafe extern "C" fn s463(_a0: usize) -> i16 { hit(463); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdxA") }
unsafe extern "C" fn s464(_a0: usize, _a1: i16) { hit(464); crate::anim2::builder::set(_a0, "m_inputValueNodeIdxA", _a1) }
unsafe extern "C" fn s465(_a0: usize) -> i16 { hit(465); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdxB") }
unsafe extern "C" fn s466(_a0: usize, _a1: i16) { hit(466); crate::anim2::builder::set(_a0, "m_inputValueNodeIdxB", _a1) }
unsafe extern "C" fn s467(_a0: usize) -> i32 { hit(467); crate::anim2::builder::get::<i32>(_a0, "m_returnAbsoluteResult") }
unsafe extern "C" fn s468(_a0: usize, _a1: i32) { hit(468); crate::anim2::builder::set(_a0, "m_returnAbsoluteResult", _a1) }
unsafe extern "C" fn s469(_a0: usize) -> i32 { hit(469); crate::anim2::builder::get::<i32>(_a0, "m_returnNegatedResult") }
unsafe extern "C" fn s470(_a0: usize, _a1: i32) { hit(470); crate::anim2::builder::set(_a0, "m_returnNegatedResult", _a1) }
unsafe extern "C" fn s471(_a0: usize) -> f32 { hit(471); crate::anim2::builder::get::<f32>(_a0, "m_valueB") }
unsafe extern "C" fn s472(_a0: usize, _a1: f32) { hit(472); crate::anim2::builder::set(_a0, "m_valueB", _a1) }
unsafe extern "C" fn s473(_a0: usize) -> usize { hit(473); _a0 }
unsafe extern "C" fn s474(_a0: usize) -> usize { hit(474); _a0 }
unsafe extern "C" fn s475(_a0: usize) -> usize { hit(475); crate::anim2::builder::node(_a0, "CFloatRandomNode") }
unsafe extern "C" fn s476(_a0: usize) -> f32 { hit(476); crate::anim2::builder::get::<f32>(_a0, "m_max") }
unsafe extern "C" fn s477(_a0: usize, _a1: f32) { hit(477); crate::anim2::builder::set(_a0, "m_max", _a1) }
unsafe extern "C" fn s478(_a0: usize) -> f32 { hit(478); crate::anim2::builder::get::<f32>(_a0, "m_min") }
unsafe extern "C" fn s479(_a0: usize, _a1: f32) { hit(479); crate::anim2::builder::set(_a0, "m_min", _a1) }
unsafe extern "C" fn s480(_a0: usize) -> usize { hit(480); _a0 }
unsafe extern "C" fn s481(_a0: usize) -> usize { hit(481); _a0 }
unsafe extern "C" fn s482(_a0: usize) -> usize { hit(482); crate::anim2::builder::node(_a0, "CFloatRangeComparisonNode") }
unsafe extern "C" fn s483(_a0: usize) -> i16 { hit(483); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s484(_a0: usize, _a1: i16) { hit(484); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s485(_a0: usize) -> i32 { hit(485); crate::anim2::builder::get::<i32>(_a0, "m_isInclusiveCheck") }
unsafe extern "C" fn s486(_a0: usize, _a1: i32) { hit(486); crate::anim2::builder::set(_a0, "m_isInclusiveCheck", _a1) }
unsafe extern "C" fn s487(_a0: usize) -> f32 { hit(487); crate::anim2::builder::get::<f32>(_a0, "m_rangeMax") }
unsafe extern "C" fn s488(_a0: usize, _a1: f32) { hit(488); crate::anim2::builder::set(_a0, "m_rangeMax", _a1) }
unsafe extern "C" fn s489(_a0: usize) -> f32 { hit(489); crate::anim2::builder::get::<f32>(_a0, "m_rangeMin") }
unsafe extern "C" fn s490(_a0: usize, _a1: f32) { hit(490); crate::anim2::builder::set(_a0, "m_rangeMin", _a1) }
unsafe extern "C" fn s491(_a0: usize) -> usize { hit(491); _a0 }
unsafe extern "C" fn s492(_a0: usize) -> usize { hit(492); _a0 }
unsafe extern "C" fn s493(_a0: usize) -> usize { hit(493); crate::anim2::builder::node(_a0, "CFloatRemapNode") }
unsafe extern "C" fn s494(_a0: usize) -> f32 { hit(494); crate::anim2::builder::get::<f32>(_a0, "m_inputRangeMax") }
unsafe extern "C" fn s495(_a0: usize, _a1: f32) { hit(495); crate::anim2::builder::set(_a0, "m_inputRangeMax", _a1) }
unsafe extern "C" fn s496(_a0: usize) -> f32 { hit(496); crate::anim2::builder::get::<f32>(_a0, "m_inputRangeMin") }
unsafe extern "C" fn s497(_a0: usize, _a1: f32) { hit(497); crate::anim2::builder::set(_a0, "m_inputRangeMin", _a1) }
unsafe extern "C" fn s498(_a0: usize) -> i16 { hit(498); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s499(_a0: usize, _a1: i16) { hit(499); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s500(_a0: usize) -> f32 { hit(500); crate::anim2::builder::get::<f32>(_a0, "m_outputRangeMax") }
unsafe extern "C" fn s501(_a0: usize, _a1: f32) { hit(501); crate::anim2::builder::set(_a0, "m_outputRangeMax", _a1) }
unsafe extern "C" fn s502(_a0: usize) -> f32 { hit(502); crate::anim2::builder::get::<f32>(_a0, "m_outputRangeMin") }
unsafe extern "C" fn s503(_a0: usize, _a1: f32) { hit(503); crate::anim2::builder::set(_a0, "m_outputRangeMin", _a1) }
unsafe extern "C" fn s504(_a0: usize) -> usize { hit(504); _a0 }
unsafe extern "C" fn s505(_a0: usize) -> usize { hit(505); _a0 }
unsafe extern "C" fn s506(_a0: usize) -> usize { hit(506); crate::anim2::builder::node(_a0, "CFloatSelectorNode") }
unsafe extern "C" fn s507(_a0: usize) -> usize { hit(507); crate::anim2::builder::part(_a0, "m_conditionNodeIndices") }
unsafe extern "C" fn s508(_a0: usize, _a1: i32) { hit(508); crate::anim2::builder::set(_a0, "m_easingOp", _a1) }
unsafe extern "C" fn s509(_a0: usize) -> usize { hit(509); crate::anim2::builder::part(_a0, "m_values") }
unsafe extern "C" fn s510(_a0: usize) -> f32 { hit(510); crate::anim2::builder::get::<f32>(_a0, "m_defaultValue") }
unsafe extern "C" fn s511(_a0: usize, _a1: f32) { hit(511); crate::anim2::builder::set(_a0, "m_defaultValue", _a1) }
unsafe extern "C" fn s512(_a0: usize) -> f32 { hit(512); crate::anim2::builder::get::<f32>(_a0, "m_easeTime") }
unsafe extern "C" fn s513(_a0: usize, _a1: f32) { hit(513); crate::anim2::builder::set(_a0, "m_easeTime", _a1) }
unsafe extern "C" fn s514(_a0: usize) -> usize { hit(514); _a0 }
unsafe extern "C" fn s515(_a0: usize) -> usize { hit(515); _a0 }
unsafe extern "C" fn s516(_a0: usize) -> usize { hit(516); crate::anim2::builder::node(_a0, "CFloatSpringNode") }
unsafe extern "C" fn s517(_a0: usize) -> f32 { hit(517); crate::anim2::builder::get::<f32>(_a0, "m_dampingRatio") }
unsafe extern "C" fn s518(_a0: usize, _a1: f32) { hit(518); crate::anim2::builder::set(_a0, "m_dampingRatio", _a1) }
unsafe extern "C" fn s519(_a0: usize) -> f32 { hit(519); crate::anim2::builder::get::<f32>(_a0, "m_hertz") }
unsafe extern "C" fn s520(_a0: usize, _a1: f32) { hit(520); crate::anim2::builder::set(_a0, "m_hertz", _a1) }
unsafe extern "C" fn s521(_a0: usize) -> i16 { hit(521); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s522(_a0: usize, _a1: i16) { hit(522); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s523(_a0: usize) -> f32 { hit(523); crate::anim2::builder::get::<f32>(_a0, "m_startValue") }
unsafe extern "C" fn s524(_a0: usize, _a1: f32) { hit(524); crate::anim2::builder::set(_a0, "m_startValue", _a1) }
unsafe extern "C" fn s525(_a0: usize) -> i32 { hit(525); crate::anim2::builder::get::<i32>(_a0, "m_useStartValue") }
unsafe extern "C" fn s526(_a0: usize, _a1: i32) { hit(526); crate::anim2::builder::set(_a0, "m_useStartValue", _a1) }
unsafe extern "C" fn s527(_a0: usize) -> usize { hit(527); _a0 }
unsafe extern "C" fn s528(_a0: usize) -> usize { hit(528); _a0 }
unsafe extern "C" fn s529(_a0: usize) -> usize { hit(529); crate::anim2::builder::node(_a0, "CFloatSwitchNode") }
unsafe extern "C" fn s530(_a0: usize) -> f32 { hit(530); crate::anim2::builder::get::<f32>(_a0, "m_falseValue") }
unsafe extern "C" fn s531(_a0: usize, _a1: f32) { hit(531); crate::anim2::builder::set(_a0, "m_falseValue", _a1) }
unsafe extern "C" fn s532(_a0: usize) -> i16 { hit(532); crate::anim2::builder::get::<i16>(_a0, "m_falseValueNodeIdx") }
unsafe extern "C" fn s533(_a0: usize, _a1: i16) { hit(533); crate::anim2::builder::set(_a0, "m_falseValueNodeIdx", _a1) }
unsafe extern "C" fn s534(_a0: usize) -> i16 { hit(534); crate::anim2::builder::get::<i16>(_a0, "m_switchValueNodeIdx") }
unsafe extern "C" fn s535(_a0: usize, _a1: i16) { hit(535); crate::anim2::builder::set(_a0, "m_switchValueNodeIdx", _a1) }
unsafe extern "C" fn s536(_a0: usize) -> f32 { hit(536); crate::anim2::builder::get::<f32>(_a0, "m_trueValue") }
unsafe extern "C" fn s537(_a0: usize, _a1: f32) { hit(537); crate::anim2::builder::set(_a0, "m_trueValue", _a1) }
unsafe extern "C" fn s538(_a0: usize) -> i16 { hit(538); crate::anim2::builder::get::<i16>(_a0, "m_trueValueNodeIdx") }
unsafe extern "C" fn s539(_a0: usize, _a1: i16) { hit(539); crate::anim2::builder::set(_a0, "m_trueValueNodeIdx", _a1) }
unsafe extern "C" fn s540(_a0: usize) -> usize { hit(540); _a0 }
unsafe extern "C" fn s541(_a0: usize) -> usize { hit(541); _a0 }
unsafe extern "C" fn s542(_a0: usize) -> usize { hit(542); crate::anim2::builder::node(_a0, "CFootEventConditionNode") }
unsafe extern "C" fn s543(_a0: usize, _a1: i32) { hit(543); crate::anim2::builder::set(_a0, "m_phaseCondition", _a1) }
unsafe extern "C" fn s544(_a0: usize, _a1: u32) { hit(544); crate::anim2::builder::set(_a0, "m_rules", _a1) }
unsafe extern "C" fn s545(_a0: usize) -> i16 { hit(545); crate::anim2::builder::get::<i16>(_a0, "m_sourceStateNodeIdx") }
unsafe extern "C" fn s546(_a0: usize, _a1: i16) { hit(546); crate::anim2::builder::set(_a0, "m_sourceStateNodeIdx", _a1) }
unsafe extern "C" fn s547(_a0: usize) -> usize { hit(547); _a0 }
unsafe extern "C" fn s548(_a0: usize) -> usize { hit(548); _a0 }
unsafe extern "C" fn s549(_a0: usize) -> usize { hit(549); crate::anim2::builder::node(_a0, "CFootIKNode") }
unsafe extern "C" fn s550(_a0: usize, _a1: i32) { hit(550); crate::anim2::builder::set(_a0, "m_blendMode", _a1) }
unsafe extern "C" fn s551(_a0: usize, _a1: u32) { hit(551); crate::anim2::builder::set_id(_a0, "m_leftFootBoneID", _a1) }
unsafe extern "C" fn s552(_a0: usize, _a1: i32) { hit(552); crate::anim2::builder::set(_a0, "m_swivelMode", _a1) }
unsafe extern "C" fn s553(_a0: usize, _a1: u32) { hit(553); crate::anim2::builder::set_id(_a0, "m_rightFootBoneID", _a1) }
unsafe extern "C" fn s554(_a0: usize) -> f32 { hit(554); crate::anim2::builder::get::<f32>(_a0, "m_blendTime") }
unsafe extern "C" fn s555(_a0: usize, _a1: f32) { hit(555); crate::anim2::builder::set(_a0, "m_blendTime", _a1) }
unsafe extern "C" fn s556(_a0: usize) -> i16 { hit(556); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s557(_a0: usize, _a1: i16) { hit(557); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s558(_a0: usize) -> i16 { hit(558); crate::anim2::builder::get::<i16>(_a0, "m_enableNodeIdx") }
unsafe extern "C" fn s559(_a0: usize, _a1: i16) { hit(559); crate::anim2::builder::set(_a0, "m_enableNodeIdx", _a1) }
unsafe extern "C" fn s560(_a0: usize) -> i32 { hit(560); crate::anim2::builder::get::<i32>(_a0, "m_isTargetInWorldSpace") }
unsafe extern "C" fn s561(_a0: usize, _a1: i32) { hit(561); crate::anim2::builder::set(_a0, "m_isTargetInWorldSpace", _a1) }
unsafe extern "C" fn s562(_a0: usize) -> f32 { hit(562); crate::anim2::builder::get::<f32>(_a0, "m_swivelOffset") }
unsafe extern "C" fn s563(_a0: usize, _a1: f32) { hit(563); crate::anim2::builder::set(_a0, "m_swivelOffset", _a1) }
unsafe extern "C" fn s564(_a0: usize) -> i16 { hit(564); crate::anim2::builder::get::<i16>(_a0, "m_leftPoleNodeIdx") }
unsafe extern "C" fn s565(_a0: usize, _a1: i16) { hit(565); crate::anim2::builder::set(_a0, "m_leftPoleNodeIdx", _a1) }
unsafe extern "C" fn s566(_a0: usize) -> i16 { hit(566); crate::anim2::builder::get::<i16>(_a0, "m_rightPoleNodeIdx") }
unsafe extern "C" fn s567(_a0: usize, _a1: i16) { hit(567); crate::anim2::builder::set(_a0, "m_rightPoleNodeIdx", _a1) }
unsafe extern "C" fn s568(_a0: usize) -> i16 { hit(568); crate::anim2::builder::get::<i16>(_a0, "m_leftTargetNodeIdx") }
unsafe extern "C" fn s569(_a0: usize, _a1: i16) { hit(569); crate::anim2::builder::set(_a0, "m_leftTargetNodeIdx", _a1) }
unsafe extern "C" fn s570(_a0: usize) -> i16 { hit(570); crate::anim2::builder::get::<i16>(_a0, "m_rightTargetNodeIdx") }
unsafe extern "C" fn s571(_a0: usize, _a1: i16) { hit(571); crate::anim2::builder::set(_a0, "m_rightTargetNodeIdx", _a1) }
unsafe extern "C" fn s572(_a0: usize) -> usize { hit(572); _a0 }
unsafe extern "C" fn s573(_a0: usize) -> usize { hit(573); _a0 }
unsafe extern "C" fn s574(_a0: usize) -> usize { hit(574); crate::anim2::builder::node(_a0, "CFootstepEventIDNode") }
unsafe extern "C" fn s575(_a0: usize, _a1: u32) { hit(575); crate::anim2::builder::set(_a0, "m_rules", _a1) }
unsafe extern "C" fn s576(_a0: usize) -> i16 { hit(576); crate::anim2::builder::get::<i16>(_a0, "m_sourceStateNodeIdx") }
unsafe extern "C" fn s577(_a0: usize, _a1: i16) { hit(577); crate::anim2::builder::set(_a0, "m_sourceStateNodeIdx", _a1) }
unsafe extern "C" fn s578(_a0: usize) -> usize { hit(578); _a0 }
unsafe extern "C" fn s579(_a0: usize) -> usize { hit(579); _a0 }
unsafe extern "C" fn s580(_a0: usize) -> usize { hit(580); crate::anim2::builder::node(_a0, "CFootstepEventPercentageThroughNode") }
unsafe extern "C" fn s581(_a0: usize, _a1: i32) { hit(581); crate::anim2::builder::set(_a0, "m_phaseCondition", _a1) }
unsafe extern "C" fn s582(_a0: usize, _a1: u32) { hit(582); crate::anim2::builder::set(_a0, "m_rules", _a1) }
unsafe extern "C" fn s583(_a0: usize) -> i16 { hit(583); crate::anim2::builder::get::<i16>(_a0, "m_sourceStateNodeIdx") }
unsafe extern "C" fn s584(_a0: usize, _a1: i16) { hit(584); crate::anim2::builder::set(_a0, "m_sourceStateNodeIdx", _a1) }
unsafe extern "C" fn s585() -> usize { hit(585); crate::trace::object(585) }
unsafe extern "C" fn s586(_a0: usize) { hit(586);  }
unsafe extern "C" fn s587(_a0: usize, _a1: usize, _a2: usize, _a3: f32, _a4: f32, _a5: f32, _a6: f32, _a7: f32, _a8: f32, _a9: f32, _a10: f32) { hit(587);  }
unsafe extern "C" fn s588(_a0: usize, _a1: usize, _a2: usize, _a3: f32, _a4: f32, _a5: f32, _a6: f32) { hit(588);  }
unsafe extern "C" fn s589(_a0: usize, _a1: usize, _a2: usize, _a3: f32, _a4: f32, _a5: f32, _a6: f32) { hit(589);  }
unsafe extern "C" fn s590(_a0: usize, _a1: f32, _a2: f32) { hit(590);  }
unsafe extern "C" fn s591(_a0: usize, _a1: usize, _a2: f32, _a3: f32, _a4: f32, _a5: f32, _a6: usize, _a7: usize, _a8: usize) { hit(591);  }
unsafe extern "C" fn s592(_a0: usize) -> S_Matrix { hit(592); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s593(_a0: usize) -> S_Matrix { hit(593); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s594(_a0: usize) -> S_Matrix { hit(594); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s595(_a0: usize) -> S_Matrix { hit(595); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s596(_a0: usize) -> S_Matrix { hit(596); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s597(_a0: usize) -> S_Matrix { hit(597); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s598(_a0: usize) -> S_Matrix { hit(598); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s599(_a0: usize) -> S_Matrix { hit(599); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s600(_a0: usize) -> S_Matrix { hit(600); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s601(_a0: usize) -> S_Matrix { hit(601); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s602(_a0: usize) -> S_Matrix { hit(602); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s603(_a0: usize, _a1: usize) -> i32 { hit(603); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s604(_a0: usize, _a1: usize, _a2: usize) -> i32 { hit(604); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s605(_a0: usize, _a1: usize, _a2: usize) { hit(605);  }
unsafe extern "C" fn s606(_a0: usize, _a1: usize, _a2: usize) { hit(606);  }
unsafe extern "C" fn s607(_a0: usize) -> i32 { hit(607); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s608(_a0: usize) -> S_Vector3 { hit(608); unsafe { crate::impls::CFrustum_GetCameraPosition(_a0) } }
unsafe extern "C" fn s609(_a0: usize) -> S_Angles { hit(609); unsafe { crate::impls::CFrustum_GetCameraAngles(_a0) } }
unsafe extern "C" fn s610(_a0: usize) -> f32 { hit(610); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s611(_a0: usize) -> f32 { hit(611); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s612(_a0: usize) -> f32 { hit(612); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s613(_a0: usize) -> f32 { hit(613); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s614(_a0: usize, _a1: i32, _a2: usize, _a3: usize) { hit(614);  }
unsafe extern "C" fn s615(_a0: usize, _a1: usize, _a2: f32) -> f32 { hit(615); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s616() -> usize { hit(616); unsafe { crate::impls::CGraphBuilder_Create() } }
unsafe extern "C" fn s617(_a0: usize) { hit(617); unsafe { crate::impls::CGraphBuilder_DeleteThis(_a0) } }
unsafe extern "C" fn s618(_a0: usize) -> S_Sandbox_InteropData { hit(618); unsafe { crate::impls::CGraphBuilder_GetErrorString(_a0) } }
unsafe extern "C" fn s619(_a0: usize, _a1: i32, _a2: usize, _a3: usize) -> S_Sandbox_InteropData { hit(619); unsafe { crate::impls::CGraphBuilder_Compile(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s620(_a0: usize, _a1: usize, _a2: S_System_Guid) -> i32 { hit(620); unsafe { crate::impls::CGraphBuilder_AddAnimation(_a0, _a1, _a2) } }
unsafe extern "C" fn s621(_a0: usize, _a1: usize, _a2: S_System_Guid, _a3: usize) -> i32 { hit(621); unsafe { crate::impls::CGraphBuilder_AddReferencedGraph(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s622(_a0: usize, _a1: usize) -> u32 { hit(622); unsafe { crate::impls::CGraphBuilder_InternID(_a0, _a1) } }
unsafe extern "C" fn s623(_a0: usize, _a1: usize, _a2: S_System_Guid) { hit(623); unsafe { crate::impls::CGraphBuilder_SetSkeleton(_a0, _a1, _a2) } }
unsafe extern "C" fn s624(_a0: usize, _a1: usize) { hit(624); unsafe { crate::impls::CGraphBuilder_SetSkeletonResource(_a0, _a1) } }
unsafe extern "C" fn s625(_a0: usize, _a1: i32, _a2: usize) { hit(625); unsafe { crate::impls::CGraphBuilder_SetAnimationResource(_a0, _a1, _a2) } }
unsafe extern "C" fn s626(_a0: usize, _a1: i32, _a2: usize) { hit(626); unsafe { crate::impls::CGraphBuilder_SetReferencedGraphResource(_a0, _a1, _a2) } }
unsafe extern "C" fn s627(_a0: usize, _a1: i32) { hit(627); unsafe { crate::impls::CGraphBuilder_AddPersistentNode(_a0, _a1) } }
unsafe extern "C" fn s628(_a0: usize, _a1: usize) { hit(628); unsafe { crate::impls::CGraphBuilder_AddControlParameter(_a0, _a1) } }
unsafe extern "C" fn s629(_a0: usize, _a1: usize, _a2: i64, _a3: f32, _a4: f32) { hit(629); unsafe { crate::impls::CGraphBuilder_AddParameterDescription(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s630(_a0: usize, _a1: usize) { hit(630); unsafe { crate::impls::CGraphBuilder_AddParameterOption(_a0, _a1) } }
unsafe extern "C" fn s631(_a0: usize, _a1: usize, _a2: i32) { hit(631); unsafe { crate::impls::CGraphBuilder_AddVirtualParameter(_a0, _a1, _a2) } }
unsafe extern "C" fn s632(_a0: usize, _a1: usize, _a2: i32) { hit(632); unsafe { crate::impls::CGraphBuilder_AddExternalGraphSlot(_a0, _a1, _a2) } }
unsafe extern "C" fn s633(_a0: usize, _a1: usize, _a2: i32) { hit(633); unsafe { crate::impls::CGraphBuilder_AddExternalPoseSlot(_a0, _a1, _a2) } }
unsafe extern "C" fn s634(_a0: usize, _a1: u32) { hit(634); crate::anim2::builder::set_id(_a0, "m_eventID", _a1) }
unsafe extern "C" fn s635(_a0: usize, _a1: i32) { hit(635); crate::anim2::builder::set(_a0, "m_eventTypeCondition", _a1) }
unsafe extern "C" fn s636(_a0: usize) -> usize { hit(636); _a0 }
unsafe extern "C" fn s637(_a0: usize) -> usize { hit(637); _a0 }
unsafe extern "C" fn s638(_a0: usize) -> usize { hit(638); crate::anim2::builder::node(_a0, "CGraphEventConditionNode") }
unsafe extern "C" fn s639(_a0: usize) -> usize { hit(639); crate::anim2::builder::part(_a0, "m_conditions") }
unsafe extern "C" fn s640(_a0: usize, _a1: u32) { hit(640); crate::anim2::builder::set(_a0, "m_rules", _a1) }
unsafe extern "C" fn s641(_a0: usize) -> i16 { hit(641); crate::anim2::builder::get::<i16>(_a0, "m_sourceStateNodeIdx") }
unsafe extern "C" fn s642(_a0: usize, _a1: i16) { hit(642); crate::anim2::builder::set(_a0, "m_sourceStateNodeIdx", _a1) }
unsafe extern "C" fn s643(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(643); crate::trace::text(unsafe { crate::impls::CHitBox_GetTag(_a0, _a1) }) }
unsafe extern "C" fn s644(_a0: usize, _a1: usize) -> usize { hit(644); crate::trace::object(644) }
unsafe extern "C" fn s645(_a0: usize) -> i32 { hit(645); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s646(_a0: usize) -> usize { hit(646); crate::trace::object(646) }
unsafe extern "C" fn s647(_a0: usize) -> S_Vector3 { hit(647); unsafe { crate::impls::Get__CHitBox_m_vMinBounds(_a0) } }
unsafe extern "C" fn s648(_a0: usize, _a1: usize) { hit(648); unsafe { crate::state::set_from::<S_Vector3>(_a0, 3, _a1) } }
unsafe extern "C" fn s649(_a0: usize) -> S_Vector3 { hit(649); unsafe { crate::impls::Get__CHitBox_m_vMaxBounds(_a0) } }
unsafe extern "C" fn s650(_a0: usize, _a1: usize) { hit(650); unsafe { crate::state::set_from::<S_Vector3>(_a0, 4, _a1) } }
unsafe extern "C" fn s651(_a0: usize) -> S_Sandbox_InteropData { hit(651); crate::trace::text(unsafe { crate::impls::Get__CHitBox_m_name(_a0) }) }
unsafe extern "C" fn s652(_a0: usize, _a1: usize) { hit(652);  }
unsafe extern "C" fn s653(_a0: usize) -> S_Sandbox_InteropData { hit(653); crate::trace::text(unsafe { crate::impls::Get__CHitBox_m_sSurfaceProperty(_a0) }) }
unsafe extern "C" fn s654(_a0: usize, _a1: usize) { hit(654);  }
unsafe extern "C" fn s655(_a0: usize) -> S_Sandbox_InteropData { hit(655); crate::trace::text(unsafe { crate::impls::Get__CHitBox_m_sBoneName(_a0) }) }
unsafe extern "C" fn s656(_a0: usize, _a1: usize) { hit(656);  }
unsafe extern "C" fn s657(_a0: usize) -> f32 { hit(657); unsafe { crate::impls::Get__CHitBox_m_flShapeRadius(_a0) } }
unsafe extern "C" fn s658(_a0: usize, _a1: f32) { hit(658); crate::state::set(_a0, 5, _a1) }
unsafe extern "C" fn s659(_a0: usize) -> u32 { hit(659); unsafe { crate::impls::Get__CHitBox_m_nBoneNameHash(_a0) } }
unsafe extern "C" fn s660(_a0: usize, _a1: u32) { hit(660); crate::state::set(_a0, 6, _a1) }
unsafe extern "C" fn s661(_a0: usize) -> S_Color32 { hit(661); unsafe { crate::impls::Get__CHitBox_m_cRenderColor(_a0) } }
unsafe extern "C" fn s662(_a0: usize, _a1: S_Color32) { hit(662); crate::state::set(_a0, 7, _a1) }
unsafe extern "C" fn s663(_a0: usize) -> u16 { hit(663); unsafe { crate::impls::Get__CHitBox_m_nHitBoxIndex(_a0) } }
unsafe extern "C" fn s664(_a0: usize, _a1: u16) { hit(664); crate::state::set(_a0, 8, _a1) }
unsafe extern "C" fn s665(_a0: usize) -> u8 { hit(665); unsafe { crate::impls::Get__CHitBox_m_nShapeType(_a0) } }
unsafe extern "C" fn s666(_a0: usize, _a1: u8) { hit(666); crate::state::set(_a0, 9, _a1) }
unsafe extern "C" fn s667(_a0: usize) -> i32 { hit(667); unsafe { crate::impls::Get__CHitBox_m_bForcedTransform(_a0) } }
unsafe extern "C" fn s668(_a0: usize, _a1: i32) { hit(668); crate::state::set(_a0, 10, _a1) }
unsafe extern "C" fn s669(_a0: usize) -> i32 { hit(669); unsafe { crate::impls::Get__CHitBox_m_bTranslationOnly(_a0) } }
unsafe extern "C" fn s670(_a0: usize, _a1: i32) { hit(670); crate::state::set(_a0, 11, _a1) }
unsafe extern "C" fn s671(_a0: usize) -> i32 { hit(671); unsafe { crate::impls::Get__CHitBox_m_bVisible(_a0) } }
unsafe extern "C" fn s672(_a0: usize, _a1: i32) { hit(672); crate::state::set(_a0, 12, _a1) }
unsafe extern "C" fn s673(_a0: usize) -> i32 { hit(673); unsafe { crate::impls::Get__CHitBox_m_bSelected(_a0) } }
unsafe extern "C" fn s674(_a0: usize, _a1: i32) { hit(674); crate::state::set(_a0, 13, _a1) }
unsafe extern "C" fn s675(_a0: usize) -> i32 { hit(675); unsafe { crate::impls::CHitBoxSet_numhitboxes(_a0) } }
unsafe extern "C" fn s676(_a0: usize, _a1: i32) -> usize { hit(676); unsafe { crate::impls::CHitBoxSet_pHitbox(_a0, _a1) } }
unsafe extern "C" fn s677(_a0: usize) -> S_Sandbox_InteropData { hit(677); crate::trace::text(unsafe { crate::impls::Get__CHitBoxSet_m_name(_a0) }) }
unsafe extern "C" fn s678(_a0: usize, _a1: usize) { hit(678);  }
unsafe extern "C" fn s679(_a0: usize) -> S_Sandbox_InteropData { hit(679); crate::trace::text(unsafe { crate::impls::Get__CHitBoxSet_m_SourceFilename(_a0) }) }
unsafe extern "C" fn s680(_a0: usize, _a1: usize) { hit(680);  }
unsafe extern "C" fn s681(_a0: usize) -> usize { hit(681); _a0 }
unsafe extern "C" fn s682(_a0: usize) -> usize { hit(682); _a0 }
unsafe extern "C" fn s683(_a0: usize) -> usize { hit(683); crate::anim2::builder::node(_a0, "CIDBasedClipSelectorNode") }
unsafe extern "C" fn s684(_a0: usize) -> usize { hit(684); crate::anim2::builder::part(_a0, "m_optionIDs") }
unsafe extern "C" fn s685(_a0: usize) -> usize { hit(685); crate::anim2::builder::part(_a0, "m_optionNodeIndices") }
unsafe extern "C" fn s686(_a0: usize) -> i16 { hit(686); crate::anim2::builder::get::<i16>(_a0, "m_fallbackNodeIdx") }
unsafe extern "C" fn s687(_a0: usize, _a1: i16) { hit(687); crate::anim2::builder::set(_a0, "m_fallbackNodeIdx", _a1) }
unsafe extern "C" fn s688(_a0: usize) -> i32 { hit(688); crate::anim2::builder::get::<i32>(_a0, "m_ignoreInvalidOptions") }
unsafe extern "C" fn s689(_a0: usize, _a1: i32) { hit(689); crate::anim2::builder::set(_a0, "m_ignoreInvalidOptions", _a1) }
unsafe extern "C" fn s690(_a0: usize) -> i16 { hit(690); crate::anim2::builder::get::<i16>(_a0, "m_parameterNodeIdx") }
unsafe extern "C" fn s691(_a0: usize, _a1: i16) { hit(691); crate::anim2::builder::set(_a0, "m_parameterNodeIdx", _a1) }
unsafe extern "C" fn s692(_a0: usize) -> usize { hit(692); _a0 }
unsafe extern "C" fn s693(_a0: usize) -> usize { hit(693); _a0 }
unsafe extern "C" fn s694(_a0: usize) -> usize { hit(694); crate::anim2::builder::node(_a0, "CIDBasedSelectorNode") }
unsafe extern "C" fn s695(_a0: usize) -> usize { hit(695); crate::anim2::builder::part(_a0, "m_optionIDs") }
unsafe extern "C" fn s696(_a0: usize) -> usize { hit(696); crate::anim2::builder::part(_a0, "m_optionNodeIndices") }
unsafe extern "C" fn s697(_a0: usize) -> i16 { hit(697); crate::anim2::builder::get::<i16>(_a0, "m_fallbackNodeIdx") }
unsafe extern "C" fn s698(_a0: usize, _a1: i16) { hit(698); crate::anim2::builder::set(_a0, "m_fallbackNodeIdx", _a1) }
unsafe extern "C" fn s699(_a0: usize) -> i32 { hit(699); crate::anim2::builder::get::<i32>(_a0, "m_ignoreInvalidOptions") }
unsafe extern "C" fn s700(_a0: usize, _a1: i32) { hit(700); crate::anim2::builder::set(_a0, "m_ignoreInvalidOptions", _a1) }
unsafe extern "C" fn s701(_a0: usize) -> i16 { hit(701); crate::anim2::builder::get::<i16>(_a0, "m_parameterNodeIdx") }
unsafe extern "C" fn s702(_a0: usize, _a1: i16) { hit(702); crate::anim2::builder::set(_a0, "m_parameterNodeIdx", _a1) }
unsafe extern "C" fn s703(_a0: usize) -> usize { hit(703); _a0 }
unsafe extern "C" fn s704(_a0: usize) -> usize { hit(704); _a0 }
unsafe extern "C" fn s705(_a0: usize) -> usize { hit(705); crate::anim2::builder::node(_a0, "CIDComparisonNode") }
unsafe extern "C" fn s706(_a0: usize) -> usize { hit(706); crate::anim2::builder::part(_a0, "m_comparisionIDs") }
unsafe extern "C" fn s707(_a0: usize, _a1: i32) { hit(707); crate::anim2::builder::set(_a0, "m_comparison", _a1) }
unsafe extern "C" fn s708(_a0: usize) -> i16 { hit(708); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s709(_a0: usize, _a1: i16) { hit(709); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s710(_a0: usize) -> usize { hit(710); _a0 }
unsafe extern "C" fn s711(_a0: usize) -> usize { hit(711); _a0 }
unsafe extern "C" fn s712(_a0: usize) -> usize { hit(712); crate::anim2::builder::node(_a0, "CIDEventConditionNode") }
unsafe extern "C" fn s713(_a0: usize) -> usize { hit(713); crate::anim2::builder::part(_a0, "m_eventIDs") }
unsafe extern "C" fn s714(_a0: usize, _a1: u32) { hit(714); crate::anim2::builder::set(_a0, "m_rules", _a1) }
unsafe extern "C" fn s715(_a0: usize) -> i16 { hit(715); crate::anim2::builder::get::<i16>(_a0, "m_sourceStateNodeIdx") }
unsafe extern "C" fn s716(_a0: usize, _a1: i16) { hit(716); crate::anim2::builder::set(_a0, "m_sourceStateNodeIdx", _a1) }
unsafe extern "C" fn s717(_a0: usize) -> usize { hit(717); _a0 }
unsafe extern "C" fn s718(_a0: usize) -> usize { hit(718); _a0 }
unsafe extern "C" fn s719(_a0: usize) -> usize { hit(719); crate::anim2::builder::node(_a0, "CIDEventNode") }
unsafe extern "C" fn s720(_a0: usize, _a1: u32) { hit(720); crate::anim2::builder::set_id(_a0, "m_defaultValue", _a1) }
unsafe extern "C" fn s721(_a0: usize, _a1: u32) { hit(721); crate::anim2::builder::set(_a0, "m_rules", _a1) }
unsafe extern "C" fn s722(_a0: usize) -> i16 { hit(722); crate::anim2::builder::get::<i16>(_a0, "m_sourceStateNodeIdx") }
unsafe extern "C" fn s723(_a0: usize, _a1: i16) { hit(723); crate::anim2::builder::set(_a0, "m_sourceStateNodeIdx", _a1) }
unsafe extern "C" fn s724(_a0: usize) -> usize { hit(724); _a0 }
unsafe extern "C" fn s725(_a0: usize) -> usize { hit(725); _a0 }
unsafe extern "C" fn s726(_a0: usize) -> usize { hit(726); crate::anim2::builder::node(_a0, "CIDEventPercentageThroughNode") }
unsafe extern "C" fn s727(_a0: usize, _a1: u32) { hit(727); crate::anim2::builder::set_id(_a0, "m_eventID", _a1) }
unsafe extern "C" fn s728(_a0: usize, _a1: u32) { hit(728); crate::anim2::builder::set(_a0, "m_rules", _a1) }
unsafe extern "C" fn s729(_a0: usize) -> i16 { hit(729); crate::anim2::builder::get::<i16>(_a0, "m_sourceStateNodeIdx") }
unsafe extern "C" fn s730(_a0: usize, _a1: i16) { hit(730); crate::anim2::builder::set(_a0, "m_sourceStateNodeIdx", _a1) }
unsafe extern "C" fn s731(_a0: usize) -> usize { hit(731); _a0 }
unsafe extern "C" fn s732(_a0: usize) -> usize { hit(732); _a0 }
unsafe extern "C" fn s733(_a0: usize) -> usize { hit(733); crate::anim2::builder::node(_a0, "CIDSelectorNode") }
unsafe extern "C" fn s734(_a0: usize) -> usize { hit(734); crate::anim2::builder::part(_a0, "m_conditionNodeIndices") }
unsafe extern "C" fn s735(_a0: usize, _a1: u32) { hit(735); crate::anim2::builder::set_id(_a0, "m_defaultValue", _a1) }
unsafe extern "C" fn s736(_a0: usize) -> usize { hit(736); crate::anim2::builder::part(_a0, "m_values") }
unsafe extern "C" fn s737(_a0: usize) -> usize { hit(737); _a0 }
unsafe extern "C" fn s738(_a0: usize) -> usize { hit(738); _a0 }
unsafe extern "C" fn s739(_a0: usize) -> usize { hit(739); crate::anim2::builder::node(_a0, "CIDSwitchNode") }
unsafe extern "C" fn s740(_a0: usize, _a1: u32) { hit(740); crate::anim2::builder::set_id(_a0, "m_falseValue", _a1) }
unsafe extern "C" fn s741(_a0: usize, _a1: u32) { hit(741); crate::anim2::builder::set_id(_a0, "m_trueValue", _a1) }
unsafe extern "C" fn s742(_a0: usize) -> i16 { hit(742); crate::anim2::builder::get::<i16>(_a0, "m_falseValueNodeIdx") }
unsafe extern "C" fn s743(_a0: usize, _a1: i16) { hit(743); crate::anim2::builder::set(_a0, "m_falseValueNodeIdx", _a1) }
unsafe extern "C" fn s744(_a0: usize) -> i16 { hit(744); crate::anim2::builder::get::<i16>(_a0, "m_switchValueNodeIdx") }
unsafe extern "C" fn s745(_a0: usize, _a1: i16) { hit(745); crate::anim2::builder::set(_a0, "m_switchValueNodeIdx", _a1) }
unsafe extern "C" fn s746(_a0: usize) -> i16 { hit(746); crate::anim2::builder::get::<i16>(_a0, "m_trueValueNodeIdx") }
unsafe extern "C" fn s747(_a0: usize, _a1: i16) { hit(747); crate::anim2::builder::set(_a0, "m_trueValueNodeIdx", _a1) }
unsafe extern "C" fn s748(_a0: usize) -> usize { hit(748); _a0 }
unsafe extern "C" fn s749(_a0: usize) -> usize { hit(749); _a0 }
unsafe extern "C" fn s750(_a0: usize) -> usize { hit(750); crate::anim2::builder::node(_a0, "CIDToFloatNode") }
unsafe extern "C" fn s751(_a0: usize) -> usize { hit(751); crate::anim2::builder::part(_a0, "m_IDs") }
unsafe extern "C" fn s752(_a0: usize) -> usize { hit(752); crate::anim2::builder::part(_a0, "m_values") }
unsafe extern "C" fn s753(_a0: usize) -> f32 { hit(753); crate::anim2::builder::get::<f32>(_a0, "m_defaultValue") }
unsafe extern "C" fn s754(_a0: usize, _a1: f32) { hit(754); crate::anim2::builder::set(_a0, "m_defaultValue", _a1) }
unsafe extern "C" fn s755(_a0: usize) -> i16 { hit(755); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s756(_a0: usize, _a1: i16) { hit(756); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s757(_a0: usize) -> usize { hit(757); _a0 }
unsafe extern "C" fn s758(_a0: usize) -> usize { hit(758); _a0 }
unsafe extern "C" fn s759(_a0: usize) -> usize { hit(759); crate::anim2::builder::node(_a0, "CIsExternalGraphSlotFilledNode") }
unsafe extern "C" fn s760(_a0: usize) -> i16 { hit(760); crate::anim2::builder::get::<i16>(_a0, "m_externalGraphNodeIdx") }
unsafe extern "C" fn s761(_a0: usize, _a1: i16) { hit(761); crate::anim2::builder::set(_a0, "m_externalGraphNodeIdx", _a1) }
unsafe extern "C" fn s762(_a0: usize) -> usize { hit(762); _a0 }
unsafe extern "C" fn s763(_a0: usize) -> usize { hit(763); _a0 }
unsafe extern "C" fn s764(_a0: usize) -> usize { hit(764); crate::anim2::builder::node(_a0, "CIsTargetSetNode") }
unsafe extern "C" fn s765(_a0: usize) -> i16 { hit(765); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s766(_a0: usize, _a1: i16) { hit(766); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s767(_a0: usize) -> usize { hit(767); _a0 }
unsafe extern "C" fn s768(_a0: usize) -> usize { hit(768); _a0 }
unsafe extern "C" fn s769(_a0: usize) -> usize { hit(769); crate::anim2::builder::node(_a0, "CLayerBlendNode") }
unsafe extern "C" fn s770(_a0: usize) -> usize { hit(770); crate::anim2::builder::part(_a0, "m_layerDefinitions") }
unsafe extern "C" fn s771(_a0: usize) -> i16 { hit(771); crate::anim2::builder::get::<i16>(_a0, "m_baseNodeIdx") }
unsafe extern "C" fn s772(_a0: usize, _a1: i16) { hit(772); crate::anim2::builder::set(_a0, "m_baseNodeIdx", _a1) }
unsafe extern "C" fn s773(_a0: usize) -> i32 { hit(773); crate::anim2::builder::get::<i32>(_a0, "m_onlySampleBaseRootMotion") }
unsafe extern "C" fn s774(_a0: usize, _a1: i32) { hit(774); crate::anim2::builder::set(_a0, "m_onlySampleBaseRootMotion", _a1) }
unsafe extern "C" fn s775(_a0: usize, _a1: i32) { hit(775); crate::anim2::builder::set(_a0, "m_blendMode", _a1) }
unsafe extern "C" fn s776(_a0: usize) -> i16 { hit(776); crate::anim2::builder::get::<i16>(_a0, "m_boneMaskValueNodeIdx") }
unsafe extern "C" fn s777(_a0: usize, _a1: i16) { hit(777); crate::anim2::builder::set(_a0, "m_boneMaskValueNodeIdx", _a1) }
unsafe extern "C" fn s778(_a0: usize) -> i32 { hit(778); crate::anim2::builder::get::<i32>(_a0, "m_ignoreEvents") }
unsafe extern "C" fn s779(_a0: usize, _a1: i32) { hit(779); crate::anim2::builder::set(_a0, "m_ignoreEvents", _a1) }
unsafe extern "C" fn s780(_a0: usize) -> i16 { hit(780); crate::anim2::builder::get::<i16>(_a0, "m_inputNodeIdx") }
unsafe extern "C" fn s781(_a0: usize, _a1: i16) { hit(781); crate::anim2::builder::set(_a0, "m_inputNodeIdx", _a1) }
unsafe extern "C" fn s782(_a0: usize) -> i32 { hit(782); crate::anim2::builder::get::<i32>(_a0, "m_isStateMachineLayer") }
unsafe extern "C" fn s783(_a0: usize, _a1: i32) { hit(783); crate::anim2::builder::set(_a0, "m_isStateMachineLayer", _a1) }
unsafe extern "C" fn s784(_a0: usize) -> i32 { hit(784); crate::anim2::builder::get::<i32>(_a0, "m_isSynchronized") }
unsafe extern "C" fn s785(_a0: usize, _a1: i32) { hit(785); crate::anim2::builder::set(_a0, "m_isSynchronized", _a1) }
unsafe extern "C" fn s786(_a0: usize) -> i16 { hit(786); crate::anim2::builder::get::<i16>(_a0, "m_rootMotionWeightValueNodeIdx") }
unsafe extern "C" fn s787(_a0: usize, _a1: i16) { hit(787); crate::anim2::builder::set(_a0, "m_rootMotionWeightValueNodeIdx", _a1) }
unsafe extern "C" fn s788(_a0: usize) -> i16 { hit(788); crate::anim2::builder::get::<i16>(_a0, "m_weightValueNodeIdx") }
unsafe extern "C" fn s789(_a0: usize, _a1: i16) { hit(789); crate::anim2::builder::set(_a0, "m_weightValueNodeIdx", _a1) }
unsafe extern "C" fn s790(_a0: usize) -> usize { hit(790); _a0 }
unsafe extern "C" fn s791(_a0: usize) -> usize { hit(791); _a0 }
unsafe extern "C" fn s792(_a0: usize) -> usize { hit(792); crate::anim2::builder::node(_a0, "CLookAtChainNode") }
unsafe extern "C" fn s793(_a0: usize) -> usize { hit(793); crate::anim2::builder::part(_a0, "m_boneIDs") }
unsafe extern "C" fn s794(_a0: usize, _a1: u32) { hit(794); crate::anim2::builder::set_id(_a0, "m_referenceBoneID", _a1) }
unsafe extern "C" fn s795(_a0: usize) -> usize { hit(795); crate::anim2::builder::part(_a0, "m_weights") }
unsafe extern "C" fn s796(_a0: usize) -> i16 { hit(796); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s797(_a0: usize, _a1: i16) { hit(797); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s798(_a0: usize) -> f32 { hit(798); crate::anim2::builder::get::<f32>(_a0, "m_pitchLimit") }
unsafe extern "C" fn s799(_a0: usize, _a1: f32) { hit(799); crate::anim2::builder::set(_a0, "m_pitchLimit", _a1) }
unsafe extern "C" fn s800(_a0: usize) -> i16 { hit(800); crate::anim2::builder::get::<i16>(_a0, "m_pitchNodeIdx") }
unsafe extern "C" fn s801(_a0: usize, _a1: i16) { hit(801); crate::anim2::builder::set(_a0, "m_pitchNodeIdx", _a1) }
unsafe extern "C" fn s802(_a0: usize) -> i16 { hit(802); crate::anim2::builder::get::<i16>(_a0, "m_targetNodeIdx") }
unsafe extern "C" fn s803(_a0: usize, _a1: i16) { hit(803); crate::anim2::builder::set(_a0, "m_targetNodeIdx", _a1) }
unsafe extern "C" fn s804(_a0: usize) -> i16 { hit(804); crate::anim2::builder::get::<i16>(_a0, "m_positionNodeIdx") }
unsafe extern "C" fn s805(_a0: usize, _a1: i16) { hit(805); crate::anim2::builder::set(_a0, "m_positionNodeIdx", _a1) }
unsafe extern "C" fn s806(_a0: usize) -> i32 { hit(806); crate::anim2::builder::get::<i32>(_a0, "m_isWorldSpaceTarget") }
unsafe extern "C" fn s807(_a0: usize, _a1: i32) { hit(807); crate::anim2::builder::set(_a0, "m_isWorldSpaceTarget", _a1) }
unsafe extern "C" fn s808(_a0: usize) -> S_Rotation { hit(808); crate::anim2::builder::get::<S_Rotation>(_a0, "m_referenceRotation") }
unsafe extern "C" fn s809(_a0: usize, _a1: usize) { hit(809); unsafe { crate::anim2::builder::set_from::<S_Rotation>(_a0, "m_referenceRotation", _a1) } }
unsafe extern "C" fn s810(_a0: usize) -> i16 { hit(810); crate::anim2::builder::get::<i16>(_a0, "m_weightNodeIdx") }
unsafe extern "C" fn s811(_a0: usize, _a1: i16) { hit(811); crate::anim2::builder::set(_a0, "m_weightNodeIdx", _a1) }
unsafe extern "C" fn s812(_a0: usize) -> f32 { hit(812); crate::anim2::builder::get::<f32>(_a0, "m_yawLimit") }
unsafe extern "C" fn s813(_a0: usize, _a1: f32) { hit(813); crate::anim2::builder::set(_a0, "m_yawLimit", _a1) }
unsafe extern "C" fn s814(_a0: usize) -> i16 { hit(814); crate::anim2::builder::get::<i16>(_a0, "m_yawNodeIdx") }
unsafe extern "C" fn s815(_a0: usize, _a1: i16) { hit(815); crate::anim2::builder::set(_a0, "m_yawNodeIdx", _a1) }
unsafe extern "C" fn s816(_a0: usize) -> usize { hit(816); unsafe { crate::impls::CMtrlSystm2ppSys_Create(_a0) } }
unsafe extern "C" fn s817(_a0: usize) { hit(817);  }
unsafe extern "C" fn s818(_a0: usize) -> i32 { hit(818); unsafe { crate::impls::CMtrlSystm2ppSys_Init(_a0) } }
unsafe extern "C" fn s819(_a0: usize) -> i32 { hit(819); unsafe { crate::impls::CMtrlSystm2ppSys_InitWithoutMaterialSystem(_a0) } }
unsafe extern "C" fn s820(_a0: usize) -> i32 { hit(820); unsafe { crate::impls::CMtrlSystm2ppSys_InitFinishSetupMaterialSystem(_a0) } }
unsafe extern "C" fn s821(_a0: usize, _a1: i32) { hit(821);  }
unsafe extern "C" fn s822(_a0: usize, _a1: usize) { hit(822);  }
unsafe extern "C" fn s823(_a0: usize, _a1: usize) { hit(823);  }
unsafe extern "C" fn s824(_a0: usize, _a1: usize, _a2: i32) { hit(824);  }
unsafe extern "C" fn s825(_a0: usize) { hit(825);  }
unsafe extern "C" fn s826(_a0: usize, _a1: i32) { hit(826); crate::state::set(_a0, 14, _a1) }
unsafe extern "C" fn s827(_a0: usize) -> i32 { hit(827); crate::state::get::<i32>(_a0, 14) }
unsafe extern "C" fn s828(_a0: usize) { hit(828);  }
unsafe extern "C" fn s829(_a0: usize, _a1: u32) -> i32 { hit(829); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s830(_a0: usize) { hit(830);  }
unsafe extern "C" fn s831(_a0: usize) -> i32 { hit(831); unsafe { crate::impls::CMtrlSystm2ppSys_IsConsoleApp(_a0) } }
unsafe extern "C" fn s832(_a0: usize) -> i32 { hit(832); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s833(_a0: usize, _a1: i32) { hit(833); unsafe { crate::impls::CMtrlSystm2ppSys_SetDedicatedServer(_a0, _a1) } }
unsafe extern "C" fn s834(_a0: usize) -> i32 { hit(834); unsafe { crate::impls::CMtrlSystm2ppSys_IsDedicatedServer(_a0) } }
unsafe extern "C" fn s835(_a0: usize) -> S_Sandbox_InteropData { hit(835); crate::trace::text(unsafe { crate::impls::CMtrlSystm2ppSys_GetContentPath(_a0) }) }
unsafe extern "C" fn s836(_a0: usize) -> S_Sandbox_InteropData { hit(836); crate::trace::text(0) }
unsafe extern "C" fn s837(_a0: usize) { hit(837); unsafe { crate::impls::CMtrlSystm2ppSys_SetInToolsMode(_a0) } }
unsafe extern "C" fn s838(_a0: usize) -> i32 { hit(838); unsafe { crate::impls::CMtrlSystm2ppSys_IsInToolsMode(_a0) } }
unsafe extern "C" fn s839(_a0: usize) -> i32 { hit(839); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s840(_a0: usize) -> i32 { hit(840); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s841(_a0: usize) { hit(841);  }
unsafe extern "C" fn s842(_a0: usize) -> i32 { hit(842); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s843(_a0: usize, _a1: usize, _a2: usize) -> usize { hit(843); crate::trace::object(843) }
unsafe extern "C" fn s844(_a0: usize) { hit(844); unsafe { crate::impls::CMtrlSystm2ppSys_SetInTestMode(_a0) } }
unsafe extern "C" fn s845(_a0: usize) -> i32 { hit(845); unsafe { crate::impls::CMtrlSystm2ppSys_IsInTestMode(_a0) } }
unsafe extern "C" fn s846(_a0: usize) { hit(846); unsafe { crate::impls::CMtrlSystm2ppSys_SetInStandaloneApp(_a0) } }
unsafe extern "C" fn s847(_a0: usize) -> i32 { hit(847); unsafe { crate::impls::CMtrlSystm2ppSys_IsStandaloneApp(_a0) } }
unsafe extern "C" fn s848(_a0: usize, _a1: u32) { hit(848); unsafe { crate::impls::CMtrlSystm2ppSys_SetSteamAppId(_a0, _a1) } }
unsafe extern "C" fn s849(_a0: usize) -> u32 { hit(849); crate::state::get::<u32>(_a0, 15) }
unsafe extern "C" fn s850(_a0: usize) { hit(850);  }
unsafe extern "C" fn s851(_a0: usize) -> i32 { hit(851); 1 }
unsafe extern "C" fn s852(_a0: usize) -> i32 { hit(852); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s853(_a0: usize) -> i32 { hit(853); unsafe { crate::impls::CModel_IsStrongHandleLoaded(_a0) } }
unsafe extern "C" fn s854(_a0: usize) -> usize { hit(854); crate::trace::object(854) }
unsafe extern "C" fn s855(_a0: usize) -> usize { hit(855); unsafe { crate::impls::CModel_GetBindingPtr(_a0) } }
unsafe extern "C" fn s856(_a0: usize) -> S_System_Guid { hit(856); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s857(_a0: usize) -> S_Sandbox_InteropData { hit(857); crate::trace::text(unsafe { crate::impls::CModel_GetModelName(_a0) }) }
unsafe extern "C" fn s858(_a0: usize) -> S_Sandbox_InteropData { hit(858); crate::trace::text(unsafe { crate::impls::CModel_GetBaseModelName(_a0) }) }
unsafe extern "C" fn s859(_a0: usize) -> S_Sandbox_InteropData { hit(859); crate::trace::text(0) }
unsafe extern "C" fn s860(_a0: usize) -> usize { hit(860); unsafe { crate::impls::CModel_GetBaseModel(_a0) } }
unsafe extern "C" fn s861(_a0: usize) -> i32 { hit(861); unsafe { crate::impls::CModel_IsTranslucent(_a0) } }
unsafe extern "C" fn s862(_a0: usize) -> i32 { hit(862); unsafe { crate::impls::CModel_IsTranslucentTwoPass(_a0) } }
unsafe extern "C" fn s863(_a0: usize) -> i32 { hit(863); unsafe { crate::impls::CModel_HasPhysics(_a0) } }
unsafe extern "C" fn s864(_a0: usize, _a1: usize) -> usize { hit(864); unsafe { crate::impls::CModel_FindModelSubKey(_a0, _a1) } }
unsafe extern "C" fn s865(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) -> i32 { hit(865); unsafe { crate::impls::CModel_GetAttachmentTransform(_a0, _a1, _a2) } }
unsafe extern "C" fn s866(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(866); crate::trace::text(unsafe { crate::impls::CModel_GetAttachmentNameFromIndex(_a0, _a1) }) }
unsafe extern "C" fn s867(_a0: usize, _a1: usize) -> i32 { hit(867); unsafe { crate::impls::CModel_GetBodyPartForName(_a0, _a1) } }
unsafe extern "C" fn s868(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(868); crate::trace::text(unsafe { crate::impls::CModel_GetBodyPartName(_a0, _a1) }) }
unsafe extern "C" fn s869(_a0: usize) -> i32 { hit(869); unsafe { crate::impls::CModel_GetNumBodyParts(_a0) } }
unsafe extern "C" fn s870(_a0: usize, _a1: i32) -> i32 { hit(870); unsafe { crate::impls::CModel_GetNumBodyPartMeshes(_a0, _a1) } }
unsafe extern "C" fn s871(_a0: usize, _a1: i32) -> u64 { hit(871); unsafe { crate::impls::CModel_GetBodyPartMask(_a0, _a1) } }
unsafe extern "C" fn s872(_a0: usize, _a1: i32, _a2: i32) -> u64 { hit(872); unsafe { crate::impls::CModel_GetBodyPartMeshMask(_a0, _a1, _a2) } }
unsafe extern "C" fn s873(_a0: usize, _a1: i32, _a2: u64) -> i32 { hit(873); unsafe { crate::impls::CModel_FindMeshIndexForMask(_a0, _a1, _a2) } }
unsafe extern "C" fn s874(_a0: usize) -> i32 { hit(874); unsafe { crate::impls::CModel_GetNumMeshGroups(_a0) } }
unsafe extern "C" fn s875(_a0: usize) -> u64 { hit(875); unsafe { crate::impls::CModel_GetDefaultMeshGroupMask(_a0) } }
unsafe extern "C" fn s876(_a0: usize, _a1: i32) -> u64 { hit(876); unsafe { crate::impls::CModel_GetMeshGroupMaskForMesh(_a0, _a1) } }
unsafe extern "C" fn s877(_a0: usize, _a1: i32, _a2: i32) -> S_Sandbox_InteropData { hit(877); crate::trace::text(unsafe { crate::impls::CModel_GetBodyPartMeshName(_a0, _a1, _a2) }) }
unsafe extern "C" fn s878(_a0: usize) -> i32 { hit(878); unsafe { crate::impls::CModel_GetNumMaterialGroups(_a0) } }
unsafe extern "C" fn s879(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(879); crate::trace::text(unsafe { crate::impls::CModel_GetMaterialGroupName(_a0, _a1) }) }
unsafe extern "C" fn s880(_a0: usize, _a1: S_Sandbox_StringToken) -> i32 { hit(880); unsafe { crate::impls::CModel_GetMaterialGroupIndex(_a0, _a1) } }
unsafe extern "C" fn s881(_a0: usize, _a1: i32) -> i32 { hit(881); unsafe { crate::impls::CModel_GetNumMaterialsInGroup(_a0, _a1) } }
unsafe extern "C" fn s882(_a0: usize, _a1: i32, _a2: i32) -> usize { hit(882); unsafe { crate::impls::CModel_GetMaterialInGroup(_a0, _a1, _a2) } }
unsafe extern "C" fn s883(_a0: usize, _a1: i32) -> i32 { hit(883); unsafe { crate::impls::CModel_GetNumSceneObjects(_a0, _a1) } }
unsafe extern "C" fn s884(_a0: usize, _a1: i32, _a2: i32) -> i32 { hit(884); unsafe { crate::impls::CModel_GetNumDrawCalls(_a0, _a1, _a2) } }
unsafe extern "C" fn s885(_a0: usize, _a1: i32, _a2: i32, _a3: usize, _a4: usize) { hit(885);  }
unsafe extern "C" fn s886(_a0: usize, _a1: i32, _a2: i32, _a3: i32) -> usize { hit(886); unsafe { crate::impls::CModel_GetMaterial(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s887(_a0: usize, _a1: i32, _a2: i32, _a3: i32) -> i32 { hit(887); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s888(_a0: usize, _a1: usize, _a2: usize, _a3: usize) { hit(888); unsafe { crate::impls::CModel_GetTotalMeshCounts(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s889(_a0: usize, _a1: i32, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize, _a7: usize, _a8: usize) { hit(889); unsafe { crate::impls::CModel_GetMeshInfo(_a0, _a1, _a2, _a3, _a4, _a5, _a6, _a7, _a8) } }
unsafe extern "C" fn s890(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(890); crate::trace::text(unsafe { crate::impls::CModel_GetMeshName(_a0, _a1) }) }
unsafe extern "C" fn s891(_a0: usize, _a1: i32, _a2: i32, _a3: usize, _a4: usize, _a5: usize, _a6: usize, _a7: usize, _a8: usize, _a9: usize, _a10: usize) { hit(891); unsafe { crate::impls::CModel_GetDrawCallInfo(_a0, _a1, _a2, _a3, _a4, _a5, _a6, _a7, _a8, _a9, _a10) } }
unsafe extern "C" fn s892(_a0: usize, _a1: i32, _a2: i32) -> usize { hit(892); unsafe { crate::impls::CModel_GetDrawCallMaterial(_a0, _a1, _a2) } }
unsafe extern "C" fn s893(_a0: usize) -> i32 { hit(893); unsafe { crate::impls::CModel_GetNumMeshes(_a0) } }
unsafe extern "C" fn s894(_a0: usize) -> i32 { hit(894); unsafe { crate::impls::CModel_ComputeMaxLODLevelUsedByModel(_a0) } }
unsafe extern "C" fn s895(_a0: usize, _a1: f32, _a2: f32) -> i32 { hit(895); unsafe { crate::impls::CModel_LODLevelForScreenSize(_a0, _a1, _a2) } }
unsafe extern "C" fn s896(_a0: usize) -> i32 { hit(896); unsafe { crate::impls::CModel_GetLODSwitchDistanceCount(_a0) } }
unsafe extern "C" fn s897(_a0: usize, _a1: i32) -> f32 { hit(897); unsafe { crate::impls::CModel_GetLODSwitchDistance(_a0, _a1) } }
unsafe extern "C" fn s898(_a0: usize, _a1: usize, _a2: usize, _a3: usize) -> i32 { hit(898); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s899(_a0: usize) -> S_BBox { hit(899); unsafe { crate::impls::CModel_GetMeshBounds(_a0) } }
unsafe extern "C" fn s900(_a0: usize) -> S_BBox { hit(900); unsafe { crate::impls::CModel_GetPhysicsBounds(_a0) } }
unsafe extern "C" fn s901(_a0: usize) -> S_BBox { hit(901); unsafe { crate::impls::CModel_GetModelRenderBounds(_a0) } }
unsafe extern "C" fn s902(_a0: usize) -> i32 { hit(902); unsafe { crate::impls::CModel_NumBones(_a0) } }
unsafe extern "C" fn s903(_a0: usize, _a1: usize) -> i32 { hit(903); unsafe { crate::impls::CModel_FindBoneIndex(_a0, _a1) } }
unsafe extern "C" fn s904(_a0: usize, _a1: u32) -> i32 { hit(904); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s905(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(905); crate::trace::text(unsafe { crate::impls::CModel_boneName(_a0, _a1) }) }
unsafe extern "C" fn s906(_a0: usize, _a1: i32) -> i32 { hit(906); unsafe { crate::impls::CModel_boneParent(_a0, _a1) } }
unsafe extern "C" fn s907(_a0: usize, _a1: i32) -> S_Transform { hit(907); unsafe { crate::impls::CModel_GetBoneTransform(_a0, _a1) } }
unsafe extern "C" fn s908(_a0: usize, _a1: i32) -> S_Vector3 { hit(908); unsafe { crate::impls::CModel_bonePosParentSpace(_a0, _a1) } }
unsafe extern "C" fn s909(_a0: usize, _a1: i32) -> S_Rotation { hit(909); unsafe { crate::impls::CModel_boneRotParentSpace(_a0, _a1) } }
unsafe extern "C" fn s910(_a0: usize) -> i32 { hit(910); unsafe { crate::impls::CModel_NumFlexControllers(_a0) } }
unsafe extern "C" fn s911(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(911); crate::trace::text(0) }
unsafe extern "C" fn s912(_a0: usize, _a1: usize) -> i32 { hit(912); unsafe { crate::impls::CModel_GetVisemeIndex(_a0, _a1) } }
unsafe extern "C" fn s913(_a0: usize, _a1: i32, _a2: i32) -> f32 { hit(913); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s914(_a0: usize) -> i32 { hit(914); unsafe { crate::impls::CModel_GetNumAnim(_a0) } }
unsafe extern "C" fn s915(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(915); crate::trace::text(unsafe { crate::impls::CModel_GetAnimationName(_a0, _a1) }) }
unsafe extern "C" fn s916(_a0: usize) -> i32 { hit(916); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s917(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(917); crate::trace::text(0) }
unsafe extern "C" fn s918(_a0: usize, _a1: usize) { hit(918); unsafe { crate::impls::CModel_GetSequenceNames(_a0, _a1) } }
unsafe extern "C" fn s919(_a0: usize) -> i32 { hit(919); unsafe { crate::impls::CModel_HasSceneObjects(_a0) } }
unsafe extern "C" fn s920(_a0: usize, _a1: usize, _a2: usize) -> i32 { hit(920); unsafe { crate::impls::CModel_MeshTrace(_a0, _a1, _a2) } }
unsafe extern "C" fn s921(_a0: usize, _a1: usize, _a2: usize) -> i32 { hit(921); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s922(_a0: usize) -> usize { hit(922); unsafe { crate::impls::CModel_GetAnimationGraph(_a0) } }
unsafe extern "C" fn s923(_a0: usize) -> usize { hit(923); crate::trace::object(923) }
unsafe extern "C" fn s924(_a0: usize) -> S_Sandbox_InteropData { hit(924); crate::trace::text(0) }
unsafe extern "C" fn s925(_a0: usize) -> usize { hit(925); unsafe { crate::impls::CModel_GetPhysicsContainer(_a0) } }
unsafe extern "C" fn s926(_a0: usize, _a1: usize, _a2: i32) -> usize { hit(926); unsafe { crate::impls::CModel_FindHitboxSetByName(_a0, _a1, _a2) } }
unsafe extern "C" fn s927(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(927); unsafe { crate::impls::CModel_FindHitboxSetIndexByName(_a0, _a1, _a2) } }
unsafe extern "C" fn s928(_a0: usize, _a1: i32, _a2: i32) -> usize { hit(928); unsafe { crate::impls::CModel_GetHitboxSetByIndex(_a0, _a1, _a2) } }
unsafe extern "C" fn s929(_a0: usize, _a1: usize) -> i32 { hit(929); unsafe { crate::impls::CModel_GetBoneIndexForHitbox(_a0, _a1) } }
unsafe extern "C" fn s930(_a0: usize, _a1: i32) -> i32 { hit(930); unsafe { crate::impls::CModel_GetHitboxSetCount(_a0, _a1) } }
unsafe extern "C" fn s931(_a0: usize) -> i32 { hit(931); unsafe { crate::impls::CModel_HasSkinnedMeshes(_a0) } }
unsafe extern "C" fn s932(_a0: usize) -> i32 { hit(932); unsafe { crate::impls::CModel_HasAnimationDrivenFlexes(_a0) } }
unsafe extern "C" fn s933(_a0: usize, _a1: i32) -> i64 { hit(933); unsafe { crate::impls::CModel_boneFlags(_a0, _a1) } }
unsafe extern "C" fn s934(_a0: usize) -> i32 { hit(934); unsafe { crate::impls::CModel_GetNumAttachments(_a0) } }
unsafe extern "C" fn s935(_a0: usize, _a1: i32) -> usize { hit(935); unsafe { crate::impls::CModel_GetAttachment(_a0, _a1) } }
unsafe extern "C" fn s936(_a0: usize) -> i32 { hit(936); unsafe { crate::impls::CModel_GetMaterialIndexCount(_a0) } }
unsafe extern "C" fn s937(_a0: usize, _a1: i32) -> usize { hit(937); unsafe { crate::impls::CModel_GetMaterialByIndex(_a0, _a1) } }
unsafe extern "C" fn s938() -> usize { hit(938); unsafe { crate::impls::CMdlnmtnnstnc_Create() } }
unsafe extern "C" fn s939(_a0: usize) { hit(939); unsafe { crate::impls::CMdlnmtnnstnc_Destroy(_a0) } }
unsafe extern "C" fn s940(_a0: usize, _a1: usize, _a2: usize) { hit(940); unsafe { crate::impls::CMdlnmtnnstnc_SetModel(_a0, _a1, _a2) } }
unsafe extern "C" fn s941(_a0: usize, _a1: usize) { hit(941); unsafe { crate::impls::CMdlnmtnnstnc_SetTransform(_a0, _a1) } }
unsafe extern "C" fn s942(_a0: usize) -> usize { hit(942); unsafe { crate::impls::CMdlnmtnnstnc_GetPose(_a0) } }
unsafe extern "C" fn s943(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(943); unsafe { crate::impls::CMdlnmtnnstnc_GetRenderBoneBoxes(_a0, _a1, _a2) } }
unsafe extern "C" fn s944(_a0: usize) { hit(944); unsafe { crate::impls::CMdlnmtnnstnc_InitAnimation(_a0) } }
unsafe extern "C" fn s945(_a0: usize, _a1: f32) { hit(945); unsafe { crate::impls::CMdlnmtnnstnc_Update(_a0, _a1) } }
unsafe extern "C" fn s946(_a0: usize) { hit(946); unsafe { crate::impls::CMdlnmtnnstnc_SetBindPose(_a0) } }
unsafe extern "C" fn s947(_a0: usize, _a1: usize, _a2: i32) { hit(947); unsafe { crate::impls::CMdlnmtnnstnc_MergeFrom(_a0, _a1, _a2) } }
unsafe extern "C" fn s948(_a0: usize) { hit(948); unsafe { crate::impls::CMdlnmtnnstnc_CalculateWorldSpaceBones(_a0) } }
unsafe extern "C" fn s949(_a0: usize) { hit(949); unsafe { crate::impls::CMdlnmtnnstnc_FinishUpdate(_a0) } }
unsafe extern "C" fn s950(_a0: usize, _a1: i32, _a2: usize) { hit(950); unsafe { crate::impls::CMdlnmtnnstnc_SetWorldSpaceRenderBoneTransform(_a0, _a1, _a2) } }
unsafe extern "C" fn s951(_a0: usize, _a1: i32) -> S_Transform { hit(951); unsafe { crate::impls::CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransform(_a0, _a1) } }
unsafe extern "C" fn s952(_a0: usize, _a1: usize) -> S_Transform { hit(952); unsafe { crate::impls::CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransform_1(_a0, _a1) } }
unsafe extern "C" fn s953(_a0: usize, _a1: i32) -> S_Transform { hit(953); unsafe { crate::impls::CMdlnmtnnstnc_GetWorldSpaceRenderBonePreviousTransform(_a0, _a1) } }
unsafe extern "C" fn s954(_a0: usize, _a1: usize) -> S_Transform { hit(954); unsafe { crate::impls::CMdlnmtnnstnc_GetWorldSpaceRenderBonePreviousTransform_1(_a0, _a1) } }
unsafe extern "C" fn s955(_a0: usize, _a1: i32) -> S_Transform { hit(955); unsafe { crate::impls::CMdlnmtnnstnc_GetLocalSpaceRenderBoneTransform(_a0, _a1) } }
unsafe extern "C" fn s956(_a0: usize, _a1: usize) -> S_Transform { hit(956); unsafe { crate::impls::CMdlnmtnnstnc_GetLocalSpaceRenderBoneTransform_1(_a0, _a1) } }
unsafe extern "C" fn s957(_a0: usize, _a1: i32) -> S_Transform { hit(957); unsafe { crate::impls::CMdlnmtnnstnc_GetWorldSpaceAnimationTransform(_a0, _a1) } }
unsafe extern "C" fn s958(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) -> i32 { hit(958); unsafe { crate::impls::CMdlnmtnnstnc_TryGetWorldSpaceRenderBoneTransform(_a0, _a1, _a2) } }
unsafe extern "C" fn s959(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) -> i32 { hit(959); unsafe { crate::impls::CMdlnmtnnstnc_TryGetLocalSpaceRenderBoneTransform(_a0, _a1, _a2) } }
unsafe extern "C" fn s960(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) -> i32 { hit(960); unsafe { crate::impls::CMdlnmtnnstnc_TryGetWorldSpaceAnimationTransform(_a0, _a1, _a2) } }
unsafe extern "C" fn s961(_a0: usize, _a1: i32, _a2: usize) { hit(961); unsafe { crate::impls::CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransforms(_a0, _a1, _a2) } }
unsafe extern "C" fn s962(_a0: usize, _a1: i32, _a2: usize) { hit(962); unsafe { crate::impls::CMdlnmtnnstnc_GetWorldSpaceRenderBonePreviousTransforms(_a0, _a1, _a2) } }
unsafe extern "C" fn s963(_a0: usize, _a1: usize) -> i32 { hit(963); unsafe { crate::impls::CMdlnmtnnstnc_GetClosestBoneIndex(_a0, _a1) } }
unsafe extern "C" fn s964(_a0: usize, _a1: i32) -> S_Transform { hit(964); unsafe { crate::impls::CMdlnmtnnstnc_GetParentSpaceBone(_a0, _a1) } }
unsafe extern "C" fn s965(_a0: usize, _a1: i32, _a2: usize) { hit(965); unsafe { crate::impls::CMdlnmtnnstnc_GetParentSpaceBones(_a0, _a1, _a2) } }
unsafe extern "C" fn s966(_a0: usize, _a1: i32, _a2: usize) { hit(966); unsafe { crate::impls::CMdlnmtnnstnc_SetParentSpaceBone(_a0, _a1, _a2) } }
unsafe extern "C" fn s967(_a0: usize) { hit(967); unsafe { crate::impls::CMdlnmtnnstnc_ResetGraphParameters(_a0) } }
unsafe extern "C" fn s968(_a0: usize, _a1: usize) { hit(968); unsafe { crate::impls::CMdlnmtnnstnc_SetAnimGraphChangedCallback(_a0, _a1) } }
unsafe extern "C" fn s969(_a0: usize, _a1: usize) { hit(969); unsafe { crate::impls::CMdlnmtnnstnc_SetAnimGraph(_a0, _a1) } }
unsafe extern "C" fn s970(_a0: usize, _a1: usize) { hit(970); unsafe { crate::impls::CMdlnmtnnstnc_SetAnimGraph_1(_a0, _a1) } }
unsafe extern "C" fn s971(_a0: usize) -> usize { hit(971); unsafe { crate::impls::CMdlnmtnnstnc_GetAnimGraph(_a0) } }
unsafe extern "C" fn s972(_a0: usize, _a1: usize) { hit(972); unsafe { crate::impls::CMdlnmtnnstnc_SetAnimGraph2(_a0, _a1) } }
unsafe extern "C" fn s973(_a0: usize, _a1: usize) { hit(973); unsafe { crate::impls::CMdlnmtnnstnc_SetAnimGraph2ControllerCreatedCallback(_a0, _a1) } }
unsafe extern "C" fn s974(_a0: usize) -> usize { hit(974); unsafe { crate::impls::CMdlnmtnnstnc_GetAnimGraph2Controller(_a0) } }
unsafe extern "C" fn s975(_a0: usize) -> f32 { hit(975); unsafe { crate::impls::CMdlnmtnnstnc_GetAnimGraph2UpdateTimeMs(_a0) } }
unsafe extern "C" fn s976(_a0: usize, _a1: i32) { hit(976);  }
unsafe extern "C" fn s977(_a0: usize) -> i32 { hit(977); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s978(_a0: usize, _a1: S_Sandbox_StringToken, _a2: f32, _a3: f32) { hit(978);  }
unsafe extern "C" fn s979(_a0: usize, _a1: i32, _a2: f32, _a3: f32) { hit(979);  }
unsafe extern "C" fn s980(_a0: usize, _a1: i32) -> f32 { hit(980); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s981(_a0: usize, _a1: S_Sandbox_StringToken) -> f32 { hit(981); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s982(_a0: usize, _a1: f32) { hit(982);  }
unsafe extern "C" fn s983(_a0: usize, _a1: S_Sandbox_StringToken, _a2: f32) { hit(983);  }
unsafe extern "C" fn s984(_a0: usize, _a1: i32, _a2: f32) { hit(984);  }
unsafe extern "C" fn s985(_a0: usize, _a1: usize) { hit(985);  }
unsafe extern "C" fn s986(_a0: usize, _a1: usize, _a2: usize, _a3: f32, _a4: f32) { hit(986);  }
unsafe extern "C" fn s987(_a0: usize) { hit(987);  }
unsafe extern "C" fn s988(_a0: usize) -> f32 { hit(988); crate::state::get::<f32>(_a0, 18) }
unsafe extern "C" fn s989(_a0: usize) -> S_Sandbox_InteropData { hit(989); crate::trace::text(0) }
unsafe extern "C" fn s990(_a0: usize, _a1: f32) { hit(990);  }
unsafe extern "C" fn s991(_a0: usize) -> f32 { hit(991); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s992(_a0: usize, _a1: S_Sandbox_StringToken, _a2: i32, _a3: usize) -> i32 { hit(992); unsafe { crate::impls::CMdlnmtnnstnc_SBox_GetAttachment(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s993(_a0: usize, _a1: i32, _a2: usize, _a3: usize) -> i32 { hit(993); unsafe { crate::impls::CMdlnmtnnstnc_GetLocalAttachments(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s994(_a0: usize, _a1: i32) { hit(994); crate::state::set(_a0, 19, _a1) }
unsafe extern "C" fn s995(_a0: usize) -> i32 { hit(995); crate::state::get::<i32>(_a0, 19) }
unsafe extern "C" fn s996(_a0: usize) -> S_Sandbox_InteropData { hit(996); crate::trace::text(unsafe { crate::impls::CMdlnmtnnstnc_GetSequence(_a0) }) }
unsafe extern "C" fn s997(_a0: usize, _a1: usize) { hit(997); unsafe { crate::impls::CMdlnmtnnstnc_SetSequence(_a0, _a1) } }
unsafe extern "C" fn s998(_a0: usize) -> f32 { hit(998); unsafe { crate::impls::CMdlnmtnnstnc_GetSequenceDuration(_a0) } }
unsafe extern "C" fn s999(_a0: usize) -> f32 { hit(999); unsafe { crate::impls::CMdlnmtnnstnc_GetSequenceCycle(_a0) } }
unsafe extern "C" fn s1000(_a0: usize, _a1: f32) { hit(1000); unsafe { crate::impls::CMdlnmtnnstnc_SetSequenceCycle(_a0, _a1) } }
unsafe extern "C" fn s1001(_a0: usize, _a1: i32) { hit(1001); unsafe { crate::impls::CMdlnmtnnstnc_SetSequenceLooping(_a0, _a1) } }
unsafe extern "C" fn s1002(_a0: usize) -> i32 { hit(1002); unsafe { crate::impls::CMdlnmtnnstnc_IsSequenceFinished(_a0) } }
unsafe extern "C" fn s1003(_a0: usize, _a1: i32) { hit(1003); unsafe { crate::impls::CMdlnmtnnstnc_SetSequenceBlending(_a0, _a1) } }
unsafe extern "C" fn s1004(_a0: usize) -> f32 { hit(1004); unsafe { crate::impls::CMdlnmtnnstnc_GetPlaybackRate(_a0) } }
unsafe extern "C" fn s1005(_a0: usize, _a1: f32) { hit(1005); unsafe { crate::impls::CMdlnmtnnstnc_SetPlaybackRate(_a0, _a1) } }
unsafe extern "C" fn s1006(_a0: usize) -> i32 { hit(1006); unsafe { crate::impls::CMdlnmtnnstnc_PendingAnimationEvents(_a0) } }
unsafe extern "C" fn s1007(_a0: usize, _a1: usize) { hit(1007); unsafe { crate::impls::CMdlnmtnnstnc_RunAnimationEvents(_a0, _a1) } }
unsafe extern "C" fn s1008(_a0: usize, _a1: usize) { hit(1008); unsafe { crate::impls::CMdlnmtnnstnc_DispatchTagEvents(_a0, _a1) } }
unsafe extern "C" fn s1009(_a0: usize) { hit(1009); unsafe { crate::impls::CMdlnmtnnstnc_ClearPhysicsBones(_a0) } }
unsafe extern "C" fn s1010(_a0: usize, _a1: u16, _a2: usize) { hit(1010); unsafe { crate::impls::CMdlnmtnnstnc_SetPhysicsBone(_a0, _a1, _a2) } }
unsafe extern "C" fn s1011(_a0: usize) -> i32 { hit(1011); unsafe { crate::impls::CMdlnmtnnstnc_HasPhysicsBones(_a0) } }
unsafe extern "C" fn s1012(_a0: usize) -> S_Transform { hit(1012); unsafe { crate::impls::CMdlnmtnnstnc_GetRootMotion(_a0) } }
unsafe extern "C" fn s1013(_a0: usize) -> f32 { hit(1013); unsafe { crate::impls::CMdlnmtnnstnc_GetDeltaTime(_a0) } }
unsafe extern "C" fn s1014(_a0: usize, _a1: usize) -> usize { hit(1014); unsafe { crate::impls::CMdlnmtnnstnc_GetAnimParameter(_a0, _a1) } }
unsafe extern "C" fn s1015(_a0: usize, _a1: i32) -> usize { hit(1015); unsafe { crate::impls::CMdlnmtnnstnc_GetAnimParameter_1(_a0, _a1) } }
unsafe extern "C" fn s1016(_a0: usize) { hit(1016); unsafe { crate::impls::CModelBuilder_DeleteThis(_a0) } }
unsafe extern "C" fn s1017() -> usize { hit(1017); unsafe { crate::impls::CModelBuilder_Create() } }
unsafe extern "C" fn s1018(_a0: usize, _a1: f32) { hit(1018); crate::state::set(_a0, 21, _a1) }
unsafe extern "C" fn s1019(_a0: usize, _a1: usize, _a2: usize) { hit(1019);  }
unsafe extern "C" fn s1020(_a0: usize, _a1: usize, _a2: usize) { hit(1020);  }
unsafe extern "C" fn s1021(_a0: usize, _a1: usize) { hit(1021);  }
unsafe extern "C" fn s1022(_a0: usize, _a1: f32) { hit(1022);  }
unsafe extern "C" fn s1023(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: i32) { hit(1023);  }
unsafe extern "C" fn s1024(_a0: usize) -> usize { hit(1024); crate::trace::object(1024) }
unsafe extern "C" fn s1025(_a0: usize, _a1: usize) -> i32 { hit(1025); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1026(_a0: usize, _a1: usize) { hit(1026);  }
unsafe extern "C" fn s1027(_a0: usize, _a1: i32, _a2: f32) { hit(1027); unsafe { crate::impls::CModelBuilder_SetLODSwitchDistance(_a0, _a1, _a2) } }
unsafe extern "C" fn s1028(_a0: usize, _a1: usize, _a2: u64, _a3: i32) { hit(1028); unsafe { crate::impls::CModelBuilder_AddRunTimeMesh(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s1029(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize) { hit(1029); unsafe { crate::impls::CModelBuilder_AddRunTimeBone(_a0, _a1, _a2, _a3, _a4, _a5) } }
unsafe extern "C" fn s1030(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: f32, _a6: i32) { hit(1030); unsafe { crate::impls::CModelBuilder_AddRunTimeAttachment(_a0, _a1, _a2, _a3, _a4, _a5, _a6) } }
unsafe extern "C" fn s1031(_a0: usize, _a1: usize) -> i32 { hit(1031); unsafe { crate::impls::CModelBuilder_AddMeshGroup(_a0, _a1) } }
unsafe extern "C" fn s1032(_a0: usize) -> usize { hit(1032); crate::trace::object(1032) }
unsafe extern "C" fn s1033(_a0: usize, _a1: usize, _a2: usize) -> usize { hit(1033); unsafe { crate::impls::CModelBuilder_AddHitBox(_a0, _a1, _a2) } }
unsafe extern "C" fn s1034(_a0: usize, _a1: u64) { hit(1034); unsafe { crate::impls::CModelBuilder_SetDefaultMeshGroupMask(_a0, _a1) } }
unsafe extern "C" fn s1035(_a0: usize, _a1: usize) { hit(1035); unsafe { crate::impls::CModelBuilder_SetPhysics_Runtime(_a0, _a1) } }
unsafe extern "C" fn s1036(_a0: usize, _a1: i32) { hit(1036);  }
unsafe extern "C" fn s1037(_a0: usize, _a1: usize) { hit(1037);  }
unsafe extern "C" fn s1038(_a0: usize, _a1: usize, _a2: i32, _a3: usize, _a4: i32) { hit(1038);  }
unsafe extern "C" fn s1039(_a0: usize, _a1: usize, _a2: i32) -> usize { hit(1039); unsafe { crate::impls::CModelBuilder_CreateRuntimeModel(_a0, _a1, _a2) } }
unsafe extern "C" fn s1040(_a0: usize) -> usize { hit(1040); _a0 }
unsafe extern "C" fn s1041(_a0: usize) -> usize { hit(1041); _a0 }
unsafe extern "C" fn s1042(_a0: usize) -> usize { hit(1042); crate::anim2::builder::node(_a0, "CNotNode") }
unsafe extern "C" fn s1043(_a0: usize) -> i16 { hit(1043); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s1044(_a0: usize, _a1: i16) { hit(1044); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s1045(_a0: usize) -> usize { hit(1045); _a0 }
unsafe extern "C" fn s1046(_a0: usize) -> usize { hit(1046); _a0 }
unsafe extern "C" fn s1047(_a0: usize) -> usize { hit(1047); crate::anim2::builder::node(_a0, "COrNode") }
unsafe extern "C" fn s1048(_a0: usize) -> usize { hit(1048); crate::anim2::builder::part(_a0, "m_conditionNodeIndices") }
unsafe extern "C" fn s1049(_a0: usize) -> usize { hit(1049); _a0 }
unsafe extern "C" fn s1050(_a0: usize) -> usize { hit(1050); _a0 }
unsafe extern "C" fn s1051(_a0: usize) -> usize { hit(1051); crate::anim2::builder::node(_a0, "COrientationWarpNode") }
unsafe extern "C" fn s1052(_a0: usize, _a1: i32) { hit(1052); crate::anim2::builder::set(_a0, "m_alignmentMode", _a1) }
unsafe extern "C" fn s1053(_a0: usize, _a1: i32) { hit(1053); crate::anim2::builder::set(_a0, "m_samplingMode", _a1) }
unsafe extern "C" fn s1054(_a0: usize) -> i16 { hit(1054); crate::anim2::builder::get::<i16>(_a0, "m_clipReferenceNodeIdx") }
unsafe extern "C" fn s1055(_a0: usize, _a1: i16) { hit(1055); crate::anim2::builder::set(_a0, "m_clipReferenceNodeIdx", _a1) }
unsafe extern "C" fn s1056(_a0: usize) -> i32 { hit(1056); crate::anim2::builder::get::<i32>(_a0, "m_isOffsetNode") }
unsafe extern "C" fn s1057(_a0: usize, _a1: i32) { hit(1057); crate::anim2::builder::set(_a0, "m_isOffsetNode", _a1) }
unsafe extern "C" fn s1058(_a0: usize) -> i32 { hit(1058); crate::anim2::builder::get::<i32>(_a0, "m_isOffsetRelativeToCharacter") }
unsafe extern "C" fn s1059(_a0: usize, _a1: i32) { hit(1059); crate::anim2::builder::set(_a0, "m_isOffsetRelativeToCharacter", _a1) }
unsafe extern "C" fn s1060(_a0: usize) -> i16 { hit(1060); crate::anim2::builder::get::<i16>(_a0, "m_targetValueNodeIdx") }
unsafe extern "C" fn s1061(_a0: usize, _a1: i16) { hit(1061); crate::anim2::builder::set(_a0, "m_targetValueNodeIdx", _a1) }
unsafe extern "C" fn s1062(_a0: usize) -> i16 { hit(1062); crate::anim2::builder::get::<i16>(_a0, "m_inputIdx0") }
unsafe extern "C" fn s1063(_a0: usize, _a1: i16) { hit(1063); crate::anim2::builder::set(_a0, "m_inputIdx0", _a1) }
unsafe extern "C" fn s1064(_a0: usize) -> i16 { hit(1064); crate::anim2::builder::get::<i16>(_a0, "m_inputIdx1") }
unsafe extern "C" fn s1065(_a0: usize, _a1: i16) { hit(1065); crate::anim2::builder::set(_a0, "m_inputIdx1", _a1) }
unsafe extern "C" fn s1066(_a0: usize) -> f32 { hit(1066); crate::anim2::builder::get::<f32>(_a0, "m_paramRangeEnd") }
unsafe extern "C" fn s1067(_a0: usize, _a1: f32) { hit(1067); crate::anim2::builder::set(_a0, "m_paramRangeEnd", _a1) }
unsafe extern "C" fn s1068(_a0: usize) -> f32 { hit(1068); crate::anim2::builder::get::<f32>(_a0, "m_paramRangeStart") }
unsafe extern "C" fn s1069(_a0: usize, _a1: f32) { hit(1069); crate::anim2::builder::set(_a0, "m_paramRangeStart", _a1) }
unsafe extern "C" fn s1070(_a0: usize) -> usize { hit(1070); _a0 }
unsafe extern "C" fn s1071(_a0: usize) -> usize { hit(1071); _a0 }
unsafe extern "C" fn s1072(_a0: usize) -> usize { hit(1072); crate::anim2::builder::node(_a0, "CParameterizedClipSelectorNode") }
unsafe extern "C" fn s1073(_a0: usize) -> usize { hit(1073); crate::anim2::builder::part(_a0, "m_optionNodeIndices") }
unsafe extern "C" fn s1074(_a0: usize) -> usize { hit(1074); crate::anim2::builder::part(_a0, "m_optionWeights") }
unsafe extern "C" fn s1075(_a0: usize) -> i32 { hit(1075); crate::anim2::builder::get::<i32>(_a0, "m_hasWeightsSet") }
unsafe extern "C" fn s1076(_a0: usize, _a1: i32) { hit(1076); crate::anim2::builder::set(_a0, "m_hasWeightsSet", _a1) }
unsafe extern "C" fn s1077(_a0: usize) -> i32 { hit(1077); crate::anim2::builder::get::<i32>(_a0, "m_ignoreInvalidOptions") }
unsafe extern "C" fn s1078(_a0: usize, _a1: i32) { hit(1078); crate::anim2::builder::set(_a0, "m_ignoreInvalidOptions", _a1) }
unsafe extern "C" fn s1079(_a0: usize) -> i16 { hit(1079); crate::anim2::builder::get::<i16>(_a0, "m_parameterNodeIdx") }
unsafe extern "C" fn s1080(_a0: usize, _a1: i16) { hit(1080); crate::anim2::builder::set(_a0, "m_parameterNodeIdx", _a1) }
unsafe extern "C" fn s1081(_a0: usize) -> usize { hit(1081); _a0 }
unsafe extern "C" fn s1082(_a0: usize) -> usize { hit(1082); _a0 }
unsafe extern "C" fn s1083(_a0: usize) -> usize { hit(1083); crate::anim2::builder::node(_a0, "CParameterizedSelectorNode") }
unsafe extern "C" fn s1084(_a0: usize) -> usize { hit(1084); crate::anim2::builder::part(_a0, "m_optionNodeIndices") }
unsafe extern "C" fn s1085(_a0: usize) -> usize { hit(1085); crate::anim2::builder::part(_a0, "m_optionWeights") }
unsafe extern "C" fn s1086(_a0: usize) -> i32 { hit(1086); crate::anim2::builder::get::<i32>(_a0, "m_hasWeightsSet") }
unsafe extern "C" fn s1087(_a0: usize, _a1: i32) { hit(1087); crate::anim2::builder::set(_a0, "m_hasWeightsSet", _a1) }
unsafe extern "C" fn s1088(_a0: usize) -> i32 { hit(1088); crate::anim2::builder::get::<i32>(_a0, "m_ignoreInvalidOptions") }
unsafe extern "C" fn s1089(_a0: usize, _a1: i32) { hit(1089); crate::anim2::builder::set(_a0, "m_ignoreInvalidOptions", _a1) }
unsafe extern "C" fn s1090(_a0: usize) -> i16 { hit(1090); crate::anim2::builder::get::<i16>(_a0, "m_parameterNodeIdx") }
unsafe extern "C" fn s1091(_a0: usize, _a1: i16) { hit(1091); crate::anim2::builder::set(_a0, "m_parameterNodeIdx", _a1) }
unsafe extern "C" fn s1092(_a0: usize) -> usize { hit(1092); _a0 }
unsafe extern "C" fn s1093(_a0: usize) -> usize { hit(1093); _a0 }
unsafe extern "C" fn s1094(_a0: usize) -> usize { hit(1094); crate::anim2::builder::node(_a0, "CPassthroughNode") }
unsafe extern "C" fn s1095(_a0: usize) -> i16 { hit(1095); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s1096(_a0: usize, _a1: i16) { hit(1096); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s1097() -> usize { hit(1097); unsafe { crate::impls::CPathEffect_Create() } }
unsafe extern "C" fn s1098(_a0: usize) { hit(1098); unsafe { crate::impls::CPathEffect_Dispose(_a0) } }
unsafe extern "C" fn s1099(_a0: usize, _a1: f32, _a2: f32, _a3: f32, _a4: f32, _a5: f32, _a6: f32, _a7: f32, _a8: usize, _a9: usize) { hit(1099); unsafe { crate::impls::CPathEffect_Apply(_a0, _a1, _a2, _a3, _a4, _a5, _a6, _a7, _a8, _a9) } }
unsafe extern "C" fn s1100(_a0: usize, _a1: usize) { hit(1100); unsafe { crate::impls::CPhysBodyDesc_SetBoneName(_a0, _a1) } }
unsafe extern "C" fn s1101(_a0: usize, _a1: S_Sandbox_StringToken) { hit(1101); unsafe { crate::impls::CPhysBodyDesc_SetSurface(_a0, _a1) } }
unsafe extern "C" fn s1102(_a0: usize, _a1: usize) { hit(1102); unsafe { crate::impls::CPhysBodyDesc_SetBindPose(_a0, _a1) } }
unsafe extern "C" fn s1103(_a0: usize, _a1: usize) { hit(1103); unsafe { crate::impls::CPhysBodyDesc_AddSphere(_a0, _a1) } }
unsafe extern "C" fn s1104(_a0: usize, _a1: usize) { hit(1104); unsafe { crate::impls::CPhysBodyDesc_AddCapsule(_a0, _a1) } }
unsafe extern "C" fn s1105(_a0: usize, _a1: usize, _a2: usize) { hit(1105); unsafe { crate::impls::CPhysBodyDesc_AddBox(_a0, _a1, _a2) } }
unsafe extern "C" fn s1106(_a0: usize, _a1: usize, _a2: i32, _a3: usize) { hit(1106); unsafe { crate::impls::CPhysBodyDesc_AddHull(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s1107(_a0: usize, _a1: usize, _a2: i32, _a3: usize, _a4: f32, _a5: f32, _a6: i32, _a7: i32, _a8: i32, _a9: i32) { hit(1107); unsafe { crate::impls::CPhysBodyDesc_AddHull_1(_a0, _a1, _a2, _a3, _a4, _a5, _a6, _a7, _a8, _a9) } }
unsafe extern "C" fn s1108(_a0: usize, _a1: usize, _a2: u32, _a3: usize, _a4: u32, _a5: usize) { hit(1108); unsafe { crate::impls::CPhysBodyDesc_AddMesh(_a0, _a1, _a2, _a3, _a4, _a5) } }
unsafe extern "C" fn s1109(_a0: usize) -> f32 { hit(1109); unsafe { crate::impls::Get__CPhysBodyDesc_m_flMass(_a0) } }
unsafe extern "C" fn s1110(_a0: usize, _a1: f32) { hit(1110); unsafe { crate::impls::Set__CPhysBodyDesc_m_flMass(_a0, _a1) } }
unsafe extern "C" fn s1111(_a0: usize) -> f32 { hit(1111); unsafe { crate::impls::Get__CPhysBodyDesc_m_flInertiaScale(_a0) } }
unsafe extern "C" fn s1112(_a0: usize, _a1: f32) { hit(1112); unsafe { crate::impls::Set__CPhysBodyDesc_m_flInertiaScale(_a0, _a1) } }
unsafe extern "C" fn s1113(_a0: usize) -> f32 { hit(1113); unsafe { crate::impls::Get__CPhysBodyDesc_m_flLinearDamping(_a0) } }
unsafe extern "C" fn s1114(_a0: usize, _a1: f32) { hit(1114); unsafe { crate::impls::Set__CPhysBodyDesc_m_flLinearDamping(_a0, _a1) } }
unsafe extern "C" fn s1115(_a0: usize) -> f32 { hit(1115); unsafe { crate::impls::Get__CPhysBodyDesc_m_flAngularDamping(_a0) } }
unsafe extern "C" fn s1116(_a0: usize, _a1: f32) { hit(1116); unsafe { crate::impls::Set__CPhysBodyDesc_m_flAngularDamping(_a0, _a1) } }
unsafe extern "C" fn s1117(_a0: usize) { hit(1117); unsafe { crate::impls::CPhysBdyDscrry_DeleteThis(_a0) } }
unsafe extern "C" fn s1118(_a0: i32, _a1: i32) -> usize { hit(1118); unsafe { crate::impls::CPhysBdyDscrry_Create(_a0, _a1) } }
unsafe extern "C" fn s1119(_a0: usize, _a1: i32) -> usize { hit(1119); unsafe { crate::impls::CPhysBdyDscrry_Get(_a0, _a1) } }
unsafe extern "C" fn s1120(_a0: usize, _a1: i32) -> usize { hit(1120); unsafe { crate::impls::CPhysBdyDscrry_GetJoint(_a0, _a1) } }
unsafe extern "C" fn s1121(_a0: usize, _a1: i32) { hit(1121); unsafe { crate::impls::CPhysBdyDscrry_AddSurface(_a0, _a1) } }
unsafe extern "C" fn s1122(_a0: usize, _a1: f32, _a2: f32, _a3: f32, _a4: f32, _a5: f32) { hit(1122); unsafe { crate::impls::CPhysSrfcPrprts_UpdatePhysics(_a0, _a1, _a2, _a3, _a4, _a5) } }
unsafe extern "C" fn s1123(_a0: usize) -> S_Sandbox_InteropData { hit(1123); crate::trace::text(unsafe { crate::impls::Get__CPhysSrfcPrprts_m_name(_a0) }) }
unsafe extern "C" fn s1124(_a0: usize, _a1: usize) { hit(1124);  }
unsafe extern "C" fn s1125(_a0: usize) -> u32 { hit(1125); crate::state::get::<u32>(_a0, 26) }
unsafe extern "C" fn s1126(_a0: usize, _a1: u32) { hit(1126); crate::state::set(_a0, 26, _a1) }
unsafe extern "C" fn s1127(_a0: usize) -> u32 { hit(1127); crate::state::get::<u32>(_a0, 27) }
unsafe extern "C" fn s1128(_a0: usize, _a1: u32) { hit(1128); crate::state::set(_a0, 27, _a1) }
unsafe extern "C" fn s1129(_a0: usize) -> i32 { hit(1129); crate::state::get::<i32>(_a0, 28) }
unsafe extern "C" fn s1130(_a0: usize, _a1: i32) { hit(1130); crate::state::set(_a0, 28, _a1) }
unsafe extern "C" fn s1131(_a0: usize) -> i32 { hit(1131); crate::state::get::<i32>(_a0, 29) }
unsafe extern "C" fn s1132(_a0: usize, _a1: i32) { hit(1132); crate::state::set(_a0, 29, _a1) }
unsafe extern "C" fn s1133(_a0: usize) -> i32 { hit(1133); crate::state::get::<i32>(_a0, 30) }
unsafe extern "C" fn s1134(_a0: usize, _a1: i32) { hit(1134); crate::state::set(_a0, 30, _a1) }
unsafe extern "C" fn s1135(_a0: usize) -> i32 { hit(1135); crate::state::get::<i32>(_a0, 31) }
unsafe extern "C" fn s1136(_a0: usize, _a1: i32) { hit(1136); crate::state::set(_a0, 31, _a1) }
unsafe extern "C" fn s1137(_a0: usize) -> i32 { hit(1137); crate::state::get::<i32>(_a0, 32) }
unsafe extern "C" fn s1138(_a0: usize, _a1: i32) { hit(1138); crate::state::set(_a0, 32, _a1) }
unsafe extern "C" fn s1139(_a0: usize) -> S_Sandbox_InteropData { hit(1139); crate::trace::text(unsafe { crate::impls::Get__CPhysSrfcPrprts_m_description(_a0) }) }
unsafe extern "C" fn s1140(_a0: usize, _a1: usize) { hit(1140);  }
unsafe extern "C" fn s1141(_a0: usize) { hit(1141);  }
unsafe extern "C" fn s1142(_a0: usize) -> i32 { hit(1142); 1 }
unsafe extern "C" fn s1143(_a0: usize) -> i32 { hit(1143); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1144(_a0: usize) -> i32 { hit(1144); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1145(_a0: usize) -> usize { hit(1145); crate::trace::object(1145) }
unsafe extern "C" fn s1146(_a0: usize) -> usize { hit(1146); unsafe { crate::impls::CPhysicsData_GetBindingPtr(_a0) } }
unsafe extern "C" fn s1147(_a0: usize) -> S_System_Guid { hit(1147); unsafe { crate::impls::CPhysicsData_GetGuid(_a0) } }
unsafe extern "C" fn s1148(_a0: usize) -> S_Sandbox_InteropData { hit(1148); crate::trace::text(0) }
unsafe extern "C" fn s1149(_a0: usize) -> u32 { hit(1149); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1150(_a0: usize) -> i32 { hit(1150); unsafe { crate::impls::CPhysicsData_GetBoneCount(_a0) } }
unsafe extern "C" fn s1151(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(1151); crate::trace::text(unsafe { crate::impls::CPhysicsData_GetBoneName(_a0, _a1) }) }
unsafe extern "C" fn s1152(_a0: usize) -> i32 { hit(1152); unsafe { crate::impls::CPhysicsData_GetPartCount(_a0) } }
unsafe extern "C" fn s1153(_a0: usize, _a1: i32) -> u32 { hit(1153); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1154(_a0: usize, _a1: i32) -> S_Transform { hit(1154); unsafe { crate::impls::CPhysicsData_GetBindPose(_a0, _a1) } }
unsafe extern "C" fn s1155(_a0: usize, _a1: i32) -> usize { hit(1155); unsafe { crate::impls::CPhysicsData_GetPart(_a0, _a1) } }
unsafe extern "C" fn s1156(_a0: usize, _a1: i32) -> usize { hit(1156); unsafe { crate::impls::CPhysicsData_GetSurfaceProperties(_a0, _a1) } }
unsafe extern "C" fn s1157(_a0: usize) -> i32 { hit(1157); unsafe { crate::impls::CPhysicsData_GetSurfacePropertiesCount(_a0) } }
unsafe extern "C" fn s1158(_a0: usize) -> i32 { hit(1158); unsafe { crate::impls::CPhysicsData_GetCollisionAttributeCount(_a0) } }
unsafe extern "C" fn s1159(_a0: usize, _a1: i32, _a2: i32) -> S_Sandbox_InteropData { hit(1159); crate::trace::text(unsafe { crate::impls::CPhysicsData_GetTag(_a0, _a1, _a2) }) }
unsafe extern "C" fn s1160(_a0: usize, _a1: i32) -> i32 { hit(1160); unsafe { crate::impls::CPhysicsData_GetTagCount(_a0, _a1) } }
unsafe extern "C" fn s1161(_a0: usize) -> i32 { hit(1161); unsafe { crate::impls::CPhysicsData_GetJointCount(_a0) } }
unsafe extern "C" fn s1162(_a0: usize, _a1: i32) -> usize { hit(1162); unsafe { crate::impls::CPhysicsData_GetJoint(_a0, _a1) } }
unsafe extern "C" fn s1163(_a0: usize) -> u16 { hit(1163); crate::state::get::<u16>(_a0, 33) }
unsafe extern "C" fn s1164(_a0: usize, _a1: u16) { hit(1164); crate::state::set(_a0, 33, _a1) }
unsafe extern "C" fn s1165() -> usize { hit(1165); crate::trace::object(1165) }
unsafe extern "C" fn s1166(_a0: usize) { hit(1166);  }
unsafe extern "C" fn s1167(_a0: usize, _a1: usize, _a2: usize, _a3: f32) { hit(1167);  }
unsafe extern "C" fn s1168(_a0: usize) { hit(1168); unsafe { crate::impls::CQueryResult_DeleteThis(_a0) } }
unsafe extern "C" fn s1169() -> usize { hit(1169); unsafe { crate::impls::CQueryResult_Create() } }
unsafe extern "C" fn s1170(_a0: usize) -> i32 { hit(1170); unsafe { crate::impls::CQueryResult_Count(_a0) } }
unsafe extern "C" fn s1171(_a0: usize, _a1: i32) -> i32 { hit(1171); unsafe { crate::impls::CQueryResult_Element(_a0, _a1) } }
unsafe extern "C" fn s1172(_a0: usize, _a1: i32) -> i32 { hit(1172); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1173(_a0: usize) { hit(1173); unsafe { crate::impls::CQueryResult_RemoveAll(_a0) } }
unsafe extern "C" fn s1174(_a0: usize) -> usize { hit(1174); _a0 }
unsafe extern "C" fn s1175(_a0: usize) -> usize { hit(1175); _a0 }
unsafe extern "C" fn s1176(_a0: usize) -> usize { hit(1176); crate::anim2::builder::node(_a0, "CReferencePoseNode") }
unsafe extern "C" fn s1177(_a0: usize) -> usize { hit(1177); _a0 }
unsafe extern "C" fn s1178(_a0: usize) -> usize { hit(1178); _a0 }
unsafe extern "C" fn s1179(_a0: usize) -> usize { hit(1179); crate::anim2::builder::node(_a0, "CReferencedGraphNode") }
unsafe extern "C" fn s1180(_a0: usize) -> i16 { hit(1180); crate::anim2::builder::get::<i16>(_a0, "m_fallbackNodeIdx") }
unsafe extern "C" fn s1181(_a0: usize, _a1: i16) { hit(1181); crate::anim2::builder::set(_a0, "m_fallbackNodeIdx", _a1) }
unsafe extern "C" fn s1182(_a0: usize) -> i16 { hit(1182); crate::anim2::builder::get::<i16>(_a0, "m_referencedGraphIdx") }
unsafe extern "C" fn s1183(_a0: usize, _a1: i16) { hit(1183); crate::anim2::builder::set(_a0, "m_referencedGraphIdx", _a1) }
unsafe extern "C" fn s1184(_a0: usize) { hit(1184); unsafe { crate::impls::CRndrttrbts_DeleteThis(_a0) } }
unsafe extern "C" fn s1185() -> usize { hit(1185); unsafe { crate::impls::CRndrttrbts_Create() } }
unsafe extern "C" fn s1186(_a0: usize, _a1: S_Sandbox_StringToken, _a2: f32) { hit(1186); unsafe { crate::impls::CRndrttrbts_SetFloatValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1187(_a0: usize, _a1: S_Sandbox_StringToken, _a2: f32) -> f32 { hit(1187); unsafe { crate::impls::CRndrttrbts_GetFloatValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1188(_a0: usize, _a1: S_Sandbox_StringToken) { hit(1188); unsafe { crate::impls::CRndrttrbts_DeleteFloatValue(_a0, _a1) } }
unsafe extern "C" fn s1189(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) { hit(1189); unsafe { crate::impls::CRndrttrbts_SetVector2DValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1190(_a0: usize, _a1: S_Sandbox_StringToken) { hit(1190); unsafe { crate::impls::CRndrttrbts_DeleteVector2DValue(_a0, _a1) } }
unsafe extern "C" fn s1191(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) { hit(1191); unsafe { crate::impls::CRndrttrbts_SetVectorValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1192(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) -> S_Vector3 { hit(1192); unsafe { crate::impls::CRndrttrbts_GetVectorValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1193(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) { hit(1193); unsafe { crate::impls::CRndrttrbts_SetVector4DValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1194(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) -> S_Vector4 { hit(1194); unsafe { crate::impls::CRndrttrbts_GetVector4DValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1195(_a0: usize, _a1: S_Sandbox_StringToken) { hit(1195); unsafe { crate::impls::CRndrttrbts_DeleteVector4DValue(_a0, _a1) } }
unsafe extern "C" fn s1196(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) { hit(1196); unsafe { crate::impls::CRndrttrbts_SetVMatrixValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1197(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) -> S_Matrix { hit(1197); unsafe { crate::impls::CRndrttrbts_GetVMatrixValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1198(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) { hit(1198); unsafe { crate::impls::CRndrttrbts_SetStringValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1199(_a0: usize, _a1: S_Sandbox_StringToken, _a2: i32) { hit(1199); unsafe { crate::impls::CRndrttrbts_SetIntValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1200(_a0: usize, _a1: S_Sandbox_StringToken, _a2: i32) -> i32 { hit(1200); unsafe { crate::impls::CRndrttrbts_GetIntValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1201(_a0: usize, _a1: S_Sandbox_StringToken) { hit(1201); unsafe { crate::impls::CRndrttrbts_DeleteIntValue(_a0, _a1) } }
unsafe extern "C" fn s1202(_a0: usize, _a1: S_Sandbox_StringToken, _a2: u8) { hit(1202); unsafe { crate::impls::CRndrttrbts_SetComboValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1203(_a0: usize, _a1: S_Sandbox_StringToken, _a2: u8) -> u8 { hit(1203); unsafe { crate::impls::CRndrttrbts_GetComboValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1204(_a0: usize, _a1: S_Sandbox_StringToken, _a2: i32) { hit(1204); unsafe { crate::impls::CRndrttrbts_SetBoolValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1205(_a0: usize, _a1: S_Sandbox_StringToken, _a2: i32) -> i32 { hit(1205); unsafe { crate::impls::CRndrttrbts_GetBoolValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1206(_a0: usize, _a1: S_Sandbox_StringToken) { hit(1206);  }
unsafe extern "C" fn s1207(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) { hit(1207); unsafe { crate::impls::CRndrttrbts_SetSamplerValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1208(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize) { hit(1208); unsafe { crate::impls::CRndrttrbts_SetPtrValue(_a0, _a1, _a2) } }
unsafe extern "C" fn s1209(_a0: usize, _a1: S_Sandbox_StringToken, _a2: i32, _a3: i32, _a4: i32, _a5: i32) { hit(1209); unsafe { crate::impls::CRndrttrbts_SetIntVector4DValue(_a0, _a1, _a2, _a3, _a4, _a5) } }
unsafe extern "C" fn s1210(_a0: usize, _a1: usize) { hit(1210); unsafe { crate::impls::CRndrttrbts_MergeToPtr(_a0, _a1) } }
unsafe extern "C" fn s1211(_a0: usize) -> i32 { hit(1211); unsafe { crate::impls::CRndrttrbts_IsEmpty(_a0) } }
unsafe extern "C" fn s1212(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(1212); unsafe { crate::impls::CRndrttrbts_AreEqual(_a0, _a1, _a2) } }
unsafe extern "C" fn s1213(_a0: usize, _a1: usize) { hit(1213); unsafe { crate::impls::CRndrttrbts_SetParent(_a0, _a1) } }
unsafe extern "C" fn s1214(_a0: usize, _a1: i32, _a2: i32) { hit(1214); unsafe { crate::impls::CRndrttrbts_Clear(_a0, _a1, _a2) } }
unsafe extern "C" fn s1215(_a0: usize) { hit(1215);  }
unsafe extern "C" fn s1216(_a0: usize) -> i32 { hit(1216); 1 }
unsafe extern "C" fn s1217(_a0: usize) -> i32 { hit(1217); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1218(_a0: usize) -> i32 { hit(1218); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1219(_a0: usize) -> usize { hit(1219); crate::trace::object(1219) }
unsafe extern "C" fn s1220(_a0: usize) -> usize { hit(1220); crate::trace::object(1220) }
unsafe extern "C" fn s1221(_a0: usize) -> S_System_Guid { hit(1221); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1222() -> usize { hit(1222); unsafe { crate::impls::CReverbEffect_Create() } }
unsafe extern "C" fn s1223(_a0: usize) { hit(1223); unsafe { crate::impls::CReverbEffect_Dispose(_a0) } }
unsafe extern "C" fn s1224(_a0: usize, _a1: f32, _a2: f32, _a3: f32, _a4: usize, _a5: usize) { hit(1224); unsafe { crate::impls::CReverbEffect_Apply(_a0, _a1, _a2, _a3, _a4, _a5) } }
unsafe extern "C" fn s1225(_a0: usize) -> usize { hit(1225); _a0 }
unsafe extern "C" fn s1226(_a0: usize) -> usize { hit(1226); _a0 }
unsafe extern "C" fn s1227(_a0: usize) -> usize { hit(1227); crate::anim2::builder::node(_a0, "CRootMotionOverrideNode") }
unsafe extern "C" fn s1228(_a0: usize) -> i16 { hit(1228); crate::anim2::builder::get::<i16>(_a0, "m_angularVelocityLimitNodeIdx") }
unsafe extern "C" fn s1229(_a0: usize, _a1: i16) { hit(1229); crate::anim2::builder::set(_a0, "m_angularVelocityLimitNodeIdx", _a1) }
unsafe extern "C" fn s1230(_a0: usize) -> i16 { hit(1230); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s1231(_a0: usize, _a1: i16) { hit(1231); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s1232(_a0: usize) -> i16 { hit(1232); crate::anim2::builder::get::<i16>(_a0, "m_desiredFacingDirectionNodeIdx") }
unsafe extern "C" fn s1233(_a0: usize, _a1: i16) { hit(1233); crate::anim2::builder::set(_a0, "m_desiredFacingDirectionNodeIdx", _a1) }
unsafe extern "C" fn s1234(_a0: usize) -> i16 { hit(1234); crate::anim2::builder::get::<i16>(_a0, "m_desiredMovingVelocityNodeIdx") }
unsafe extern "C" fn s1235(_a0: usize, _a1: i16) { hit(1235); crate::anim2::builder::set(_a0, "m_desiredMovingVelocityNodeIdx", _a1) }
unsafe extern "C" fn s1236(_a0: usize) -> i16 { hit(1236); crate::anim2::builder::get::<i16>(_a0, "m_linearVelocityLimitNodeIdx") }
unsafe extern "C" fn s1237(_a0: usize, _a1: i16) { hit(1237); crate::anim2::builder::set(_a0, "m_linearVelocityLimitNodeIdx", _a1) }
unsafe extern "C" fn s1238(_a0: usize) -> f32 { hit(1238); crate::anim2::builder::get::<f32>(_a0, "m_maxAngularVelocity") }
unsafe extern "C" fn s1239(_a0: usize, _a1: f32) { hit(1239); crate::anim2::builder::set(_a0, "m_maxAngularVelocity", _a1) }
unsafe extern "C" fn s1240(_a0: usize) -> f32 { hit(1240); crate::anim2::builder::get::<f32>(_a0, "m_maxLinearVelocity") }
unsafe extern "C" fn s1241(_a0: usize, _a1: f32) { hit(1241); crate::anim2::builder::set(_a0, "m_maxLinearVelocity", _a1) }
unsafe extern "C" fn s1242(_a0: usize) -> u8 { hit(1242); crate::anim2::builder::get::<u8>(_a0, "m_overrideFlags") }
unsafe extern "C" fn s1243(_a0: usize, _a1: u8) { hit(1243); crate::anim2::builder::set(_a0, "m_overrideFlags", _a1) }
unsafe extern "C" fn s1244(_a0: usize) -> usize { hit(1244); _a0 }
unsafe extern "C" fn s1245(_a0: usize) -> usize { hit(1245); _a0 }
unsafe extern "C" fn s1246(_a0: usize) -> usize { hit(1246); crate::anim2::builder::node(_a0, "CScaleNode") }
unsafe extern "C" fn s1247(_a0: usize) -> i16 { hit(1247); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s1248(_a0: usize, _a1: i16) { hit(1248); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s1249(_a0: usize) -> i16 { hit(1249); crate::anim2::builder::get::<i16>(_a0, "m_enableNodeIdx") }
unsafe extern "C" fn s1250(_a0: usize, _a1: i16) { hit(1250); crate::anim2::builder::set(_a0, "m_enableNodeIdx", _a1) }
unsafe extern "C" fn s1251(_a0: usize) -> i16 { hit(1251); crate::anim2::builder::get::<i16>(_a0, "m_maskNodeIdx") }
unsafe extern "C" fn s1252(_a0: usize, _a1: i16) { hit(1252); crate::anim2::builder::set(_a0, "m_maskNodeIdx", _a1) }
unsafe extern "C" fn s1253(_a0: usize) -> usize { hit(1253); _a0 }
unsafe extern "C" fn s1254(_a0: usize) -> usize { hit(1254); _a0 }
unsafe extern "C" fn s1255(_a0: usize) -> usize { hit(1255); crate::anim2::builder::node(_a0, "CSelectorNode") }
unsafe extern "C" fn s1256(_a0: usize) -> usize { hit(1256); crate::anim2::builder::part(_a0, "m_conditionNodeIndices") }
unsafe extern "C" fn s1257(_a0: usize) -> usize { hit(1257); crate::anim2::builder::part(_a0, "m_optionNodeIndices") }
unsafe extern "C" fn s1258() -> usize { hit(1258); unsafe { crate::impls::CSmplPCMWvDt_Create() } }
unsafe extern "C" fn s1259(_a0: usize) { hit(1259); unsafe { crate::impls::CSmplPCMWvDt_Dispose(_a0) } }
unsafe extern "C" fn s1260(_a0: usize, _a1: usize, _a2: i32) { hit(1260); unsafe { crate::impls::CSmplPCMWvDt_ParseMP3File(_a0, _a1, _a2) } }
unsafe extern "C" fn s1261(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(1261); unsafe { crate::impls::CSmplPCMWvDt_ParseOGGFile(_a0, _a1, _a2) } }
unsafe extern "C" fn s1262(_a0: usize) -> S_Sandbox_InteropData { hit(1262); unsafe { crate::impls::CSmplPCMWvDt_TakePCMData(_a0) } }
unsafe extern "C" fn s1263(_a0: usize) -> u32 { hit(1263); crate::state::get::<u32>(_a0, 34) }
unsafe extern "C" fn s1264(_a0: usize, _a1: u32) { hit(1264); crate::state::set(_a0, 34, _a1) }
unsafe extern "C" fn s1265(_a0: usize) -> u32 { hit(1265); crate::state::get::<u32>(_a0, 35) }
unsafe extern "C" fn s1266(_a0: usize, _a1: u32) { hit(1266); crate::state::set(_a0, 35, _a1) }
unsafe extern "C" fn s1267(_a0: usize) -> u32 { hit(1267); crate::state::get::<u32>(_a0, 36) }
unsafe extern "C" fn s1268(_a0: usize, _a1: u32) { hit(1268); crate::state::set(_a0, 36, _a1) }
unsafe extern "C" fn s1269(_a0: usize) -> u32 { hit(1269); crate::state::get::<u32>(_a0, 37) }
unsafe extern "C" fn s1270(_a0: usize, _a1: u32) { hit(1270); crate::state::set(_a0, 37, _a1) }
unsafe extern "C" fn s1271(_a0: usize) -> u32 { hit(1271); crate::state::get::<u32>(_a0, 38) }
unsafe extern "C" fn s1272(_a0: usize, _a1: u32) { hit(1272); crate::state::set(_a0, 38, _a1) }
unsafe extern "C" fn s1273(_a0: usize) -> f32 { hit(1273); crate::state::get::<f32>(_a0, 39) }
unsafe extern "C" fn s1274(_a0: usize, _a1: f32) { hit(1274); crate::state::set(_a0, 39, _a1) }
unsafe extern "C" fn s1275(_a0: usize) -> usize { hit(1275); _a0 }
unsafe extern "C" fn s1276(_a0: usize) -> usize { hit(1276); _a0 }
unsafe extern "C" fn s1277(_a0: usize) -> usize { hit(1277); crate::anim2::builder::node(_a0, "CSpeedScaleNode") }
unsafe extern "C" fn s1278(_a0: usize) -> i16 { hit(1278); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s1279(_a0: usize, _a1: i16) { hit(1279); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s1280(_a0: usize) -> i16 { hit(1280); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s1281(_a0: usize, _a1: i16) { hit(1281); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s1282(_a0: usize) -> usize { hit(1282); _a0 }
unsafe extern "C" fn s1283(_a0: usize) -> usize { hit(1283); _a0 }
unsafe extern "C" fn s1284(_a0: usize) -> usize { hit(1284); crate::anim2::builder::node(_a0, "CStateCompletedConditionNode") }
unsafe extern "C" fn s1285(_a0: usize) -> i16 { hit(1285); crate::anim2::builder::get::<i16>(_a0, "m_sourceStateNodeIdx") }
unsafe extern "C" fn s1286(_a0: usize, _a1: i16) { hit(1286); crate::anim2::builder::set(_a0, "m_sourceStateNodeIdx", _a1) }
unsafe extern "C" fn s1287(_a0: usize) -> f32 { hit(1287); crate::anim2::builder::get::<f32>(_a0, "m_transitionDuration") }
unsafe extern "C" fn s1288(_a0: usize, _a1: f32) { hit(1288); crate::anim2::builder::set(_a0, "m_transitionDuration", _a1) }
unsafe extern "C" fn s1289(_a0: usize) -> i16 { hit(1289); crate::anim2::builder::get::<i16>(_a0, "m_transitionDurationOverrideNodeIdx") }
unsafe extern "C" fn s1290(_a0: usize, _a1: i16) { hit(1290); crate::anim2::builder::set(_a0, "m_transitionDurationOverrideNodeIdx", _a1) }
unsafe extern "C" fn s1291(_a0: usize) -> i32 { hit(1291); crate::anim2::builder::get::<i32>(_a0, "m_requireFullyInState") }
unsafe extern "C" fn s1292(_a0: usize, _a1: i32) { hit(1292); crate::anim2::builder::set(_a0, "m_requireFullyInState", _a1) }
unsafe extern "C" fn s1293(_a0: usize) -> usize { hit(1293); _a0 }
unsafe extern "C" fn s1294(_a0: usize) -> usize { hit(1294); _a0 }
unsafe extern "C" fn s1295(_a0: usize) -> usize { hit(1295); crate::anim2::builder::node(_a0, "CStateMachineNode") }
unsafe extern "C" fn s1296(_a0: usize) -> usize { hit(1296); crate::anim2::builder::part(_a0, "m_stateDefinition") }
unsafe extern "C" fn s1297(_a0: usize) -> i16 { hit(1297); crate::anim2::builder::get::<i16>(_a0, "m_defaultStateIndex") }
unsafe extern "C" fn s1298(_a0: usize, _a1: i16) { hit(1298); crate::anim2::builder::set(_a0, "m_defaultStateIndex", _a1) }
unsafe extern "C" fn s1299(_a0: usize) -> usize { hit(1299); crate::anim2::builder::part(_a0, "m_transitionDefinition") }
unsafe extern "C" fn s1300(_a0: usize) -> i16 { hit(1300); crate::anim2::builder::get::<i16>(_a0, "m_entryConditionNodeIdx") }
unsafe extern "C" fn s1301(_a0: usize, _a1: i16) { hit(1301); crate::anim2::builder::set(_a0, "m_entryConditionNodeIdx", _a1) }
unsafe extern "C" fn s1302(_a0: usize) -> i16 { hit(1302); crate::anim2::builder::get::<i16>(_a0, "m_stateNodeIdx") }
unsafe extern "C" fn s1303(_a0: usize, _a1: i16) { hit(1303); crate::anim2::builder::set(_a0, "m_stateNodeIdx", _a1) }
unsafe extern "C" fn s1304(_a0: usize) -> i32 { hit(1304); crate::anim2::builder::get::<i32>(_a0, "m_canBeForced") }
unsafe extern "C" fn s1305(_a0: usize, _a1: i32) { hit(1305); crate::anim2::builder::set(_a0, "m_canBeForced", _a1) }
unsafe extern "C" fn s1306(_a0: usize) -> i16 { hit(1306); crate::anim2::builder::get::<i16>(_a0, "m_conditionNodeIdx") }
unsafe extern "C" fn s1307(_a0: usize, _a1: i16) { hit(1307); crate::anim2::builder::set(_a0, "m_conditionNodeIdx", _a1) }
unsafe extern "C" fn s1308(_a0: usize) -> i16 { hit(1308); crate::anim2::builder::get::<i16>(_a0, "m_targetStateIdx") }
unsafe extern "C" fn s1309(_a0: usize, _a1: i16) { hit(1309); crate::anim2::builder::set(_a0, "m_targetStateIdx", _a1) }
unsafe extern "C" fn s1310(_a0: usize) -> i16 { hit(1310); crate::anim2::builder::get::<i16>(_a0, "m_transitionNodeIdx") }
unsafe extern "C" fn s1311(_a0: usize, _a1: i16) { hit(1311); crate::anim2::builder::set(_a0, "m_transitionNodeIdx", _a1) }
unsafe extern "C" fn s1312(_a0: usize) -> usize { hit(1312); _a0 }
unsafe extern "C" fn s1313(_a0: usize) -> usize { hit(1313); _a0 }
unsafe extern "C" fn s1314(_a0: usize) -> usize { hit(1314); crate::anim2::builder::node(_a0, "CStateNode") }
unsafe extern "C" fn s1315(_a0: usize) -> usize { hit(1315); crate::anim2::builder::part(_a0, "m_entryEvents") }
unsafe extern "C" fn s1316(_a0: usize) -> usize { hit(1316); crate::anim2::builder::part(_a0, "m_exitEvents") }
unsafe extern "C" fn s1317(_a0: usize) -> usize { hit(1317); crate::anim2::builder::part(_a0, "m_fullyInStateEvents") }
unsafe extern "C" fn s1318(_a0: usize) -> usize { hit(1318); crate::anim2::builder::part(_a0, "m_timedElapsedEvents") }
unsafe extern "C" fn s1319(_a0: usize) -> usize { hit(1319); crate::anim2::builder::part(_a0, "m_timedRemainingEvents") }
unsafe extern "C" fn s1320(_a0: usize) -> i16 { hit(1320); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s1321(_a0: usize, _a1: i16) { hit(1321); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s1322(_a0: usize) -> i32 { hit(1322); crate::anim2::builder::get::<i32>(_a0, "m_isOffState") }
unsafe extern "C" fn s1323(_a0: usize, _a1: i32) { hit(1323); crate::anim2::builder::set(_a0, "m_isOffState", _a1) }
unsafe extern "C" fn s1324(_a0: usize) -> i16 { hit(1324); crate::anim2::builder::get::<i16>(_a0, "m_layerBoneMaskNodeIdx") }
unsafe extern "C" fn s1325(_a0: usize, _a1: i16) { hit(1325); crate::anim2::builder::set(_a0, "m_layerBoneMaskNodeIdx", _a1) }
unsafe extern "C" fn s1326(_a0: usize) -> i16 { hit(1326); crate::anim2::builder::get::<i16>(_a0, "m_layerRootMotionWeightNodeIdx") }
unsafe extern "C" fn s1327(_a0: usize, _a1: i16) { hit(1327); crate::anim2::builder::set(_a0, "m_layerRootMotionWeightNodeIdx", _a1) }
unsafe extern "C" fn s1328(_a0: usize) -> i16 { hit(1328); crate::anim2::builder::get::<i16>(_a0, "m_layerWeightNodeIdx") }
unsafe extern "C" fn s1329(_a0: usize, _a1: i16) { hit(1329); crate::anim2::builder::set(_a0, "m_layerWeightNodeIdx", _a1) }
unsafe extern "C" fn s1330(_a0: usize) -> i32 { hit(1330); crate::anim2::builder::get::<i32>(_a0, "m_useActualElapsedTimeInStateForTimedEvents") }
unsafe extern "C" fn s1331(_a0: usize, _a1: i32) { hit(1331); crate::anim2::builder::set(_a0, "m_useActualElapsedTimeInStateForTimedEvents", _a1) }
unsafe extern "C" fn s1332(_a0: usize, _a1: i32) { hit(1332); crate::anim2::builder::set(_a0, "m_comparisonOperator", _a1) }
unsafe extern "C" fn s1333(_a0: usize, _a1: u32) { hit(1333); crate::anim2::builder::set_id(_a0, "m_ID", _a1) }
unsafe extern "C" fn s1334(_a0: usize) -> f32 { hit(1334); crate::anim2::builder::get::<f32>(_a0, "m_timeValue") }
unsafe extern "C" fn s1335(_a0: usize, _a1: f32) { hit(1335); crate::anim2::builder::set(_a0, "m_timeValue", _a1) }
unsafe extern "C" fn s1336(_a0: usize) -> usize { hit(1336); _a0 }
unsafe extern "C" fn s1337(_a0: usize) -> usize { hit(1337); _a0 }
unsafe extern "C" fn s1338(_a0: usize) -> usize { hit(1338); crate::anim2::builder::node(_a0, "CSyncEventIndexConditionNode") }
unsafe extern "C" fn s1339(_a0: usize, _a1: i32) { hit(1339); crate::anim2::builder::set(_a0, "m_triggerMode", _a1) }
unsafe extern "C" fn s1340(_a0: usize) -> i16 { hit(1340); crate::anim2::builder::get::<i16>(_a0, "m_sourceStateNodeIdx") }
unsafe extern "C" fn s1341(_a0: usize, _a1: i16) { hit(1341); crate::anim2::builder::set(_a0, "m_sourceStateNodeIdx", _a1) }
unsafe extern "C" fn s1342(_a0: usize) -> i32 { hit(1342); crate::anim2::builder::get::<i32>(_a0, "m_syncEventIdx") }
unsafe extern "C" fn s1343(_a0: usize, _a1: i32) { hit(1343); crate::anim2::builder::set(_a0, "m_syncEventIdx", _a1) }
unsafe extern "C" fn s1344(_a0: usize) -> usize { hit(1344); _a0 }
unsafe extern "C" fn s1345(_a0: usize) -> usize { hit(1345); _a0 }
unsafe extern "C" fn s1346(_a0: usize) -> usize { hit(1346); crate::anim2::builder::node(_a0, "CTargetInfoNode") }
unsafe extern "C" fn s1347(_a0: usize, _a1: i32) { hit(1347); crate::anim2::builder::set(_a0, "m_infoType", _a1) }
unsafe extern "C" fn s1348(_a0: usize) -> i16 { hit(1348); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s1349(_a0: usize, _a1: i16) { hit(1349); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s1350(_a0: usize) -> i16 { hit(1350); crate::anim2::builder::get::<i16>(_a0, "m_relativeToNodeIdx") }
unsafe extern "C" fn s1351(_a0: usize, _a1: i16) { hit(1351); crate::anim2::builder::set(_a0, "m_relativeToNodeIdx", _a1) }
unsafe extern "C" fn s1352(_a0: usize) -> i32 { hit(1352); crate::anim2::builder::get::<i32>(_a0, "m_isWorldSpaceTarget") }
unsafe extern "C" fn s1353(_a0: usize, _a1: i32) { hit(1353); crate::anim2::builder::set(_a0, "m_isWorldSpaceTarget", _a1) }
unsafe extern "C" fn s1354(_a0: usize) -> usize { hit(1354); _a0 }
unsafe extern "C" fn s1355(_a0: usize) -> usize { hit(1355); _a0 }
unsafe extern "C" fn s1356(_a0: usize) -> usize { hit(1356); crate::anim2::builder::node(_a0, "CTargetOffsetNode") }
unsafe extern "C" fn s1357(_a0: usize) -> i16 { hit(1357); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s1358(_a0: usize, _a1: i16) { hit(1358); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s1359(_a0: usize) -> i32 { hit(1359); crate::anim2::builder::get::<i32>(_a0, "m_isBoneSpaceOffset") }
unsafe extern "C" fn s1360(_a0: usize, _a1: i32) { hit(1360); crate::anim2::builder::set(_a0, "m_isBoneSpaceOffset", _a1) }
unsafe extern "C" fn s1361(_a0: usize) -> i32 { hit(1361); crate::anim2::builder::get::<i32>(_a0, "m_followTargetRotation") }
unsafe extern "C" fn s1362(_a0: usize, _a1: i32) { hit(1362); crate::anim2::builder::set(_a0, "m_followTargetRotation", _a1) }
unsafe extern "C" fn s1363(_a0: usize) -> S_Rotation { hit(1363); crate::anim2::builder::get::<S_Rotation>(_a0, "m_rotationOffset") }
unsafe extern "C" fn s1364(_a0: usize, _a1: usize) { hit(1364); unsafe { crate::anim2::builder::set_from::<S_Rotation>(_a0, "m_rotationOffset", _a1) } }
unsafe extern "C" fn s1365(_a0: usize) -> S_Vector3 { hit(1365); crate::anim2::builder::get::<S_Vector3>(_a0, "m_translationOffset") }
unsafe extern "C" fn s1366(_a0: usize, _a1: usize) { hit(1366); unsafe { crate::anim2::builder::set_from::<S_Vector3>(_a0, "m_translationOffset", _a1) } }
unsafe extern "C" fn s1367(_a0: usize) -> i16 { hit(1367); crate::anim2::builder::get::<i16>(_a0, "m_translationOffsetNodeIdx") }
unsafe extern "C" fn s1368(_a0: usize, _a1: i16) { hit(1368); crate::anim2::builder::set(_a0, "m_translationOffsetNodeIdx", _a1) }
unsafe extern "C" fn s1369(_a0: usize) -> usize { hit(1369); _a0 }
unsafe extern "C" fn s1370(_a0: usize) -> usize { hit(1370); _a0 }
unsafe extern "C" fn s1371(_a0: usize) -> usize { hit(1371); crate::anim2::builder::node(_a0, "CTargetPointNode") }
unsafe extern "C" fn s1372(_a0: usize) -> i16 { hit(1372); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s1373(_a0: usize, _a1: i16) { hit(1373); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s1374(_a0: usize) -> i32 { hit(1374); crate::anim2::builder::get::<i32>(_a0, "m_isWorldSpaceTarget") }
unsafe extern "C" fn s1375(_a0: usize, _a1: i32) { hit(1375); crate::anim2::builder::set(_a0, "m_isWorldSpaceTarget", _a1) }
unsafe extern "C" fn s1376(_a0: usize) -> usize { hit(1376); _a0 }
unsafe extern "C" fn s1377(_a0: usize) -> usize { hit(1377); _a0 }
unsafe extern "C" fn s1378(_a0: usize) -> usize { hit(1378); crate::anim2::builder::node(_a0, "CTargetSelectorNode") }
unsafe extern "C" fn s1379(_a0: usize, _a1: u32) { hit(1379); crate::anim2::builder::set_id(_a0, "m_alignmentBoneID", _a1) }
unsafe extern "C" fn s1380(_a0: usize) -> usize { hit(1380); crate::anim2::builder::part(_a0, "m_optionNodeIndices") }
unsafe extern "C" fn s1381(_a0: usize) -> i32 { hit(1381); crate::anim2::builder::get::<i32>(_a0, "m_ignoreInvalidOptions") }
unsafe extern "C" fn s1382(_a0: usize, _a1: i32) { hit(1382); crate::anim2::builder::set(_a0, "m_ignoreInvalidOptions", _a1) }
unsafe extern "C" fn s1383(_a0: usize) -> i32 { hit(1383); crate::anim2::builder::get::<i32>(_a0, "m_isWorldSpaceTarget") }
unsafe extern "C" fn s1384(_a0: usize, _a1: i32) { hit(1384); crate::anim2::builder::set(_a0, "m_isWorldSpaceTarget", _a1) }
unsafe extern "C" fn s1385(_a0: usize) -> f32 { hit(1385); crate::anim2::builder::get::<f32>(_a0, "m_orientationScoreWeight") }
unsafe extern "C" fn s1386(_a0: usize, _a1: f32) { hit(1386); crate::anim2::builder::set(_a0, "m_orientationScoreWeight", _a1) }
unsafe extern "C" fn s1387(_a0: usize) -> i16 { hit(1387); crate::anim2::builder::get::<i16>(_a0, "m_parameterNodeIdx") }
unsafe extern "C" fn s1388(_a0: usize, _a1: i16) { hit(1388); crate::anim2::builder::set(_a0, "m_parameterNodeIdx", _a1) }
unsafe extern "C" fn s1389(_a0: usize) -> f32 { hit(1389); crate::anim2::builder::get::<f32>(_a0, "m_positionScoreWeight") }
unsafe extern "C" fn s1390(_a0: usize, _a1: f32) { hit(1390); crate::anim2::builder::set(_a0, "m_positionScoreWeight", _a1) }
unsafe extern "C" fn s1391(_a0: usize) -> usize { hit(1391); _a0 }
unsafe extern "C" fn s1392(_a0: usize) -> usize { hit(1392); _a0 }
unsafe extern "C" fn s1393(_a0: usize) -> usize { hit(1393); crate::anim2::builder::node(_a0, "CTargetWarpNode") }
unsafe extern "C" fn s1394(_a0: usize, _a1: u32) { hit(1394); crate::anim2::builder::set_id(_a0, "m_alignmentBoneID", _a1) }
unsafe extern "C" fn s1395(_a0: usize, _a1: i32) { hit(1395); crate::anim2::builder::set(_a0, "m_samplingMode", _a1) }
unsafe extern "C" fn s1396(_a0: usize, _a1: i32) { hit(1396); crate::anim2::builder::set(_a0, "m_targetUpdateRule", _a1) }
unsafe extern "C" fn s1397(_a0: usize) -> i32 { hit(1397); crate::anim2::builder::get::<i32>(_a0, "m_alignWithTargetAtLastWarpEvent") }
unsafe extern "C" fn s1398(_a0: usize, _a1: i32) { hit(1398); crate::anim2::builder::set(_a0, "m_alignWithTargetAtLastWarpEvent", _a1) }
unsafe extern "C" fn s1399(_a0: usize) -> i32 { hit(1399); crate::anim2::builder::get::<i32>(_a0, "m_allowTargetUpdate") }
unsafe extern "C" fn s1400(_a0: usize, _a1: i32) { hit(1400); crate::anim2::builder::set(_a0, "m_allowTargetUpdate", _a1) }
unsafe extern "C" fn s1401(_a0: usize) -> i16 { hit(1401); crate::anim2::builder::get::<i16>(_a0, "m_clipReferenceNodeIdx") }
unsafe extern "C" fn s1402(_a0: usize, _a1: i16) { hit(1402); crate::anim2::builder::set(_a0, "m_clipReferenceNodeIdx", _a1) }
unsafe extern "C" fn s1403(_a0: usize) -> f32 { hit(1403); crate::anim2::builder::get::<f32>(_a0, "m_lerpFallbackDistanceThreshold") }
unsafe extern "C" fn s1404(_a0: usize, _a1: f32) { hit(1404); crate::anim2::builder::set(_a0, "m_lerpFallbackDistanceThreshold", _a1) }
unsafe extern "C" fn s1405(_a0: usize) -> f32 { hit(1405); crate::anim2::builder::get::<f32>(_a0, "m_maxTangentLength") }
unsafe extern "C" fn s1406(_a0: usize, _a1: f32) { hit(1406); crate::anim2::builder::set(_a0, "m_maxTangentLength", _a1) }
unsafe extern "C" fn s1407(_a0: usize) -> f32 { hit(1407); crate::anim2::builder::get::<f32>(_a0, "m_samplingPositionErrorThresholdSq") }
unsafe extern "C" fn s1408(_a0: usize, _a1: f32) { hit(1408); crate::anim2::builder::set(_a0, "m_samplingPositionErrorThresholdSq", _a1) }
unsafe extern "C" fn s1409(_a0: usize) -> f32 { hit(1409); crate::anim2::builder::get::<f32>(_a0, "m_targetUpdateAngleThresholdRadians") }
unsafe extern "C" fn s1410(_a0: usize, _a1: f32) { hit(1410); crate::anim2::builder::set(_a0, "m_targetUpdateAngleThresholdRadians", _a1) }
unsafe extern "C" fn s1411(_a0: usize) -> f32 { hit(1411); crate::anim2::builder::get::<f32>(_a0, "m_targetUpdateDistanceThreshold") }
unsafe extern "C" fn s1412(_a0: usize, _a1: f32) { hit(1412); crate::anim2::builder::set(_a0, "m_targetUpdateDistanceThreshold", _a1) }
unsafe extern "C" fn s1413(_a0: usize) -> i16 { hit(1413); crate::anim2::builder::get::<i16>(_a0, "m_targetValueNodeIdx") }
unsafe extern "C" fn s1414(_a0: usize, _a1: i16) { hit(1414); crate::anim2::builder::set(_a0, "m_targetValueNodeIdx", _a1) }
unsafe extern "C" fn s1415(_a0: usize) -> usize { hit(1415); _a0 }
unsafe extern "C" fn s1416(_a0: usize) -> usize { hit(1416); _a0 }
unsafe extern "C" fn s1417(_a0: usize) -> usize { hit(1417); crate::anim2::builder::node(_a0, "CTimeConditionNode") }
unsafe extern "C" fn s1418(_a0: usize, _a1: i32) { hit(1418); crate::anim2::builder::set(_a0, "m_operator", _a1) }
unsafe extern "C" fn s1419(_a0: usize, _a1: i32) { hit(1419); crate::anim2::builder::set(_a0, "m_type", _a1) }
unsafe extern "C" fn s1420(_a0: usize) -> f32 { hit(1420); crate::anim2::builder::get::<f32>(_a0, "m_comparand") }
unsafe extern "C" fn s1421(_a0: usize, _a1: f32) { hit(1421); crate::anim2::builder::set(_a0, "m_comparand", _a1) }
unsafe extern "C" fn s1422(_a0: usize) -> i16 { hit(1422); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s1423(_a0: usize, _a1: i16) { hit(1423); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s1424(_a0: usize) -> i16 { hit(1424); crate::anim2::builder::get::<i16>(_a0, "m_sourceStateNodeIdx") }
unsafe extern "C" fn s1425(_a0: usize, _a1: i16) { hit(1425); crate::anim2::builder::set(_a0, "m_sourceStateNodeIdx", _a1) }
unsafe extern "C" fn s1426(_a0: usize) -> usize { hit(1426); _a0 }
unsafe extern "C" fn s1427(_a0: usize) -> usize { hit(1427); _a0 }
unsafe extern "C" fn s1428(_a0: usize) -> usize { hit(1428); crate::anim2::builder::node(_a0, "CTimeControlledClipNode") }
unsafe extern "C" fn s1429(_a0: usize) -> usize { hit(1429); crate::anim2::builder::part(_a0, "m_graphEvents") }
unsafe extern "C" fn s1430(_a0: usize) -> i16 { hit(1430); crate::anim2::builder::get::<i16>(_a0, "m_dataSlotIdx") }
unsafe extern "C" fn s1431(_a0: usize, _a1: i16) { hit(1431); crate::anim2::builder::set(_a0, "m_dataSlotIdx", _a1) }
unsafe extern "C" fn s1432(_a0: usize) -> i16 { hit(1432); crate::anim2::builder::get::<i16>(_a0, "m_playInReverseValueNodeIdx") }
unsafe extern "C" fn s1433(_a0: usize, _a1: i16) { hit(1433); crate::anim2::builder::set(_a0, "m_playInReverseValueNodeIdx", _a1) }
unsafe extern "C" fn s1434(_a0: usize) -> i32 { hit(1434); crate::anim2::builder::get::<i32>(_a0, "m_sampleRootMotion") }
unsafe extern "C" fn s1435(_a0: usize, _a1: i32) { hit(1435); crate::anim2::builder::set(_a0, "m_sampleRootMotion", _a1) }
unsafe extern "C" fn s1436(_a0: usize) -> i16 { hit(1436); crate::anim2::builder::get::<i16>(_a0, "m_timeValueNodeIdx") }
unsafe extern "C" fn s1437(_a0: usize, _a1: i16) { hit(1437); crate::anim2::builder::set(_a0, "m_timeValueNodeIdx", _a1) }
unsafe extern "C" fn s1438(_a0: usize) -> usize { hit(1438); _a0 }
unsafe extern "C" fn s1439(_a0: usize) -> usize { hit(1439); _a0 }
unsafe extern "C" fn s1440(_a0: usize) -> usize { hit(1440); crate::anim2::builder::node(_a0, "CTransitionEventConditionNode") }
unsafe extern "C" fn s1441(_a0: usize, _a1: u32) { hit(1441); crate::anim2::builder::set_id(_a0, "m_requireRuleID", _a1) }
unsafe extern "C" fn s1442(_a0: usize, _a1: i32) { hit(1442); crate::anim2::builder::set(_a0, "m_ruleCondition", _a1) }
unsafe extern "C" fn s1443(_a0: usize, _a1: u32) { hit(1443); crate::anim2::builder::set(_a0, "m_rules", _a1) }
unsafe extern "C" fn s1444(_a0: usize) -> i16 { hit(1444); crate::anim2::builder::get::<i16>(_a0, "m_sourceStateNodeIdx") }
unsafe extern "C" fn s1445(_a0: usize, _a1: i16) { hit(1445); crate::anim2::builder::set(_a0, "m_sourceStateNodeIdx", _a1) }
unsafe extern "C" fn s1446(_a0: usize) -> usize { hit(1446); _a0 }
unsafe extern "C" fn s1447(_a0: usize) -> usize { hit(1447); _a0 }
unsafe extern "C" fn s1448(_a0: usize) -> usize { hit(1448); crate::anim2::builder::node(_a0, "CTransitionNode") }
unsafe extern "C" fn s1449(_a0: usize, _a1: i32) { hit(1449); crate::anim2::builder::set(_a0, "m_blendWeightEasingOp", _a1) }
unsafe extern "C" fn s1450(_a0: usize, _a1: i32) { hit(1450); crate::anim2::builder::set(_a0, "m_rootMotionBlend", _a1) }
unsafe extern "C" fn s1451(_a0: usize) -> f32 { hit(1451); crate::anim2::builder::get::<f32>(_a0, "m_boneMaskBlendInTimePercentage") }
unsafe extern "C" fn s1452(_a0: usize, _a1: f32) { hit(1452); crate::anim2::builder::set(_a0, "m_boneMaskBlendInTimePercentage", _a1) }
unsafe extern "C" fn s1453(_a0: usize) -> f32 { hit(1453); crate::anim2::builder::get::<f32>(_a0, "m_duration") }
unsafe extern "C" fn s1454(_a0: usize, _a1: f32) { hit(1454); crate::anim2::builder::set(_a0, "m_duration", _a1) }
unsafe extern "C" fn s1455(_a0: usize) -> i16 { hit(1455); crate::anim2::builder::get::<i16>(_a0, "m_durationOverrideNodeIdx") }
unsafe extern "C" fn s1456(_a0: usize, _a1: i16) { hit(1456); crate::anim2::builder::set(_a0, "m_durationOverrideNodeIdx", _a1) }
unsafe extern "C" fn s1457(_a0: usize) -> i16 { hit(1457); crate::anim2::builder::get::<i16>(_a0, "m_startBoneMaskNodeIdx") }
unsafe extern "C" fn s1458(_a0: usize, _a1: i16) { hit(1458); crate::anim2::builder::set(_a0, "m_startBoneMaskNodeIdx", _a1) }
unsafe extern "C" fn s1459(_a0: usize) -> i16 { hit(1459); crate::anim2::builder::get::<i16>(_a0, "m_targetStateNodeIdx") }
unsafe extern "C" fn s1460(_a0: usize, _a1: i16) { hit(1460); crate::anim2::builder::set(_a0, "m_targetStateNodeIdx", _a1) }
unsafe extern "C" fn s1461(_a0: usize) -> i16 { hit(1461); crate::anim2::builder::get::<i16>(_a0, "m_targetSyncIDNodeIdx") }
unsafe extern "C" fn s1462(_a0: usize, _a1: i16) { hit(1462); crate::anim2::builder::set(_a0, "m_targetSyncIDNodeIdx", _a1) }
unsafe extern "C" fn s1463(_a0: usize) -> f32 { hit(1463); crate::anim2::builder::get::<f32>(_a0, "m_timeOffset") }
unsafe extern "C" fn s1464(_a0: usize, _a1: f32) { hit(1464); crate::anim2::builder::set(_a0, "m_timeOffset", _a1) }
unsafe extern "C" fn s1465(_a0: usize) -> i16 { hit(1465); crate::anim2::builder::get::<i16>(_a0, "m_timeOffsetOverrideNodeIdx") }
unsafe extern "C" fn s1466(_a0: usize, _a1: i16) { hit(1466); crate::anim2::builder::set(_a0, "m_timeOffsetOverrideNodeIdx", _a1) }
unsafe extern "C" fn s1467(_a0: usize) -> u32 { hit(1467); crate::anim2::builder::get::<u32>(_a0, "m_transitionOptions") }
unsafe extern "C" fn s1468(_a0: usize, _a1: u32) { hit(1468); crate::anim2::builder::set(_a0, "m_transitionOptions", _a1) }
unsafe extern "C" fn s1469(_a0: usize) -> usize { hit(1469); _a0 }
unsafe extern "C" fn s1470(_a0: usize) -> usize { hit(1470); _a0 }
unsafe extern "C" fn s1471(_a0: usize) -> usize { hit(1471); crate::anim2::builder::node(_a0, "CTwoBoneIKNode") }
unsafe extern "C" fn s1472(_a0: usize, _a1: i32) { hit(1472); crate::anim2::builder::set(_a0, "m_blendMode", _a1) }
unsafe extern "C" fn s1473(_a0: usize, _a1: i32) { hit(1473); crate::anim2::builder::set(_a0, "m_swivelMode", _a1) }
unsafe extern "C" fn s1474(_a0: usize, _a1: u32) { hit(1474); crate::anim2::builder::set_id(_a0, "m_effectorBoneID", _a1) }
unsafe extern "C" fn s1475(_a0: usize) -> f32 { hit(1475); crate::anim2::builder::get::<f32>(_a0, "m_blendTime") }
unsafe extern "C" fn s1476(_a0: usize, _a1: f32) { hit(1476); crate::anim2::builder::set(_a0, "m_blendTime", _a1) }
unsafe extern "C" fn s1477(_a0: usize) -> f32 { hit(1477); crate::anim2::builder::get::<f32>(_a0, "m_chainRotationWeight") }
unsafe extern "C" fn s1478(_a0: usize, _a1: f32) { hit(1478); crate::anim2::builder::set(_a0, "m_chainRotationWeight", _a1) }
unsafe extern "C" fn s1479(_a0: usize) -> i16 { hit(1479); crate::anim2::builder::get::<i16>(_a0, "m_poleTargetNodeIdx") }
unsafe extern "C" fn s1480(_a0: usize, _a1: i16) { hit(1480); crate::anim2::builder::set(_a0, "m_poleTargetNodeIdx", _a1) }
unsafe extern "C" fn s1481(_a0: usize) -> f32 { hit(1481); crate::anim2::builder::get::<f32>(_a0, "m_swivelOffset") }
unsafe extern "C" fn s1482(_a0: usize, _a1: f32) { hit(1482); crate::anim2::builder::set(_a0, "m_swivelOffset", _a1) }
unsafe extern "C" fn s1483(_a0: usize) -> i16 { hit(1483); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s1484(_a0: usize, _a1: i16) { hit(1484); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s1485(_a0: usize) -> i16 { hit(1485); crate::anim2::builder::get::<i16>(_a0, "m_effectorTargetNodeIdx") }
unsafe extern "C" fn s1486(_a0: usize, _a1: i16) { hit(1486); crate::anim2::builder::set(_a0, "m_effectorTargetNodeIdx", _a1) }
unsafe extern "C" fn s1487(_a0: usize) -> i16 { hit(1487); crate::anim2::builder::get::<i16>(_a0, "m_enableNodeIdx") }
unsafe extern "C" fn s1488(_a0: usize, _a1: i16) { hit(1488); crate::anim2::builder::set(_a0, "m_enableNodeIdx", _a1) }
unsafe extern "C" fn s1489(_a0: usize) -> i32 { hit(1489); crate::anim2::builder::get::<i32>(_a0, "m_isTargetInWorldSpace") }
unsafe extern "C" fn s1490(_a0: usize, _a1: i32) { hit(1490); crate::anim2::builder::set(_a0, "m_isTargetInWorldSpace", _a1) }
unsafe extern "C" fn s1491(_a0: usize) -> i16 { hit(1491); crate::anim2::builder::get::<i16>(_a0, "m_weightNodeIdx") }
unsafe extern "C" fn s1492(_a0: usize, _a1: i16) { hit(1492); crate::anim2::builder::set(_a0, "m_weightNodeIdx", _a1) }
unsafe extern "C" fn s1493() -> usize { hit(1493); crate::trace::object(1493) }
unsafe extern "C" fn s1494(_a0: usize) { hit(1494);  }
unsafe extern "C" fn s1495(_a0: usize) -> usize { hit(1495); crate::trace::object(1495) }
unsafe extern "C" fn s1496(_a0: usize) -> i32 { hit(1496); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1497(_a0: usize, _a1: usize) { hit(1497);  }
unsafe extern "C" fn s1498(_a0: usize) -> usize { hit(1498); crate::anim2::builder::add_part(_a0) }
unsafe extern "C" fn s1499(_a0: usize) -> usize { hit(1499); crate::anim2::builder::add_part(_a0) }
unsafe extern "C" fn s1500(_a0: usize) -> usize { hit(1500); crate::anim2::builder::add_part(_a0) }
unsafe extern "C" fn s1501(_a0: usize) -> usize { hit(1501); crate::anim2::builder::add_part(_a0) }
unsafe extern "C" fn s1502(_a0: usize) -> usize { hit(1502); crate::anim2::builder::add_part(_a0) }
unsafe extern "C" fn s1503(_a0: usize) -> usize { hit(1503); crate::anim2::builder::add_part(_a0) }
unsafe extern "C" fn s1504(_a0: usize) { hit(1504); unsafe { crate::impls::CtlVctrCtlStrng_DeleteThis(_a0) } }
unsafe extern "C" fn s1505(_a0: i32, _a1: i32) -> usize { hit(1505); unsafe { crate::impls::CtlVctrCtlStrng_Create(_a0, _a1) } }
unsafe extern "C" fn s1506(_a0: usize) -> i32 { hit(1506); unsafe { crate::impls::CtlVctrCtlStrng_Count(_a0) } }
unsafe extern "C" fn s1507(_a0: usize, _a1: i32) { hit(1507); unsafe { crate::impls::CtlVctrCtlStrng_SetCount(_a0, _a1) } }
unsafe extern "C" fn s1508(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(1508); crate::trace::text(unsafe { crate::impls::CtlVctrCtlStrng_Element(_a0, _a1) }) }
unsafe extern "C" fn s1509(_a0: usize) -> usize { hit(1509); crate::anim2::builder::add_part(_a0) }
unsafe extern "C" fn s1510(_a0: usize) { hit(1510);  }
unsafe extern "C" fn s1511(_a0: i32, _a1: i32) -> usize { hit(1511); crate::trace::object(1511) }
unsafe extern "C" fn s1512(_a0: usize) -> i32 { hit(1512); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1513(_a0: usize, _a1: i32) -> S_MeshTraceOutput { hit(1513); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1514(_a0: usize) { hit(1514); unsafe { crate::impls::CtlVctrPhyscsTrc_Result_DeleteThis(_a0) } }
unsafe extern "C" fn s1515(_a0: i32, _a1: i32) -> usize { hit(1515); unsafe { crate::impls::CtlVctrPhyscsTrc_Result_Create(_a0, _a1) } }
unsafe extern "C" fn s1516(_a0: usize) -> i32 { hit(1516); unsafe { crate::impls::CtlVctrPhyscsTrc_Result_Count(_a0) } }
unsafe extern "C" fn s1517(_a0: usize, _a1: i32) -> S_PhysicsTrace_Result { hit(1517); unsafe { crate::impls::CtlVctrPhyscsTrc_Result_Element(_a0, _a1) } }
unsafe extern "C" fn s1518(_a0: usize) { hit(1518); unsafe { crate::impls::CtlVctrPhyscsTrc_Result_RemoveAll(_a0) } }
unsafe extern "C" fn s1519(_a0: usize, _a1: u32) { hit(1519); crate::anim2::builder::push_id(_a0, _a1) }
unsafe extern "C" fn s1520(_a0: usize, _a1: usize) { hit(1520); unsafe { crate::anim2::builder::push_from::<S_Vector2>(_a0, _a1) } }
unsafe extern "C" fn s1521(_a0: usize) { hit(1521); unsafe { crate::impls::CtlVctrVctr_DeleteThis(_a0) } }
unsafe extern "C" fn s1522(_a0: i32, _a1: i32) -> usize { hit(1522); unsafe { crate::impls::CtlVctrVctr_Create(_a0, _a1) } }
unsafe extern "C" fn s1523(_a0: usize) -> i32 { hit(1523); unsafe { crate::impls::CtlVctrVctr_Count(_a0) } }
unsafe extern "C" fn s1524(_a0: usize, _a1: i32) { hit(1524); unsafe { crate::impls::CtlVctrVctr_SetCount(_a0, _a1) } }
unsafe extern "C" fn s1525(_a0: usize, _a1: i32) -> S_Vector3 { hit(1525); unsafe { crate::impls::CtlVctrVctr_Element(_a0, _a1) } }
unsafe extern "C" fn s1526(_a0: usize) -> usize { hit(1526); crate::trace::object(1526) }
unsafe extern "C" fn s1527(_a0: usize) { hit(1527);  }
unsafe extern "C" fn s1528(_a0: i32, _a1: i32) -> usize { hit(1528); crate::trace::object(1528) }
unsafe extern "C" fn s1529(_a0: usize) -> i32 { hit(1529); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1530(_a0: usize, _a1: i32) { hit(1530);  }
unsafe extern "C" fn s1531(_a0: usize, _a1: i32) -> f32 { hit(1531); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1532(_a0: usize, _a1: f32) { hit(1532); unsafe { crate::impls::CtlVctrflt_Add(_a0, _a1) } }
unsafe extern "C" fn s1533(_a0: usize, _a1: i32) { hit(1533); crate::anim2::builder::push(_a0, _a1) }
unsafe extern "C" fn s1534(_a0: usize) { hit(1534); unsafe { crate::impls::CtlVctrnt32_DeleteThis(_a0) } }
unsafe extern "C" fn s1535(_a0: i32, _a1: i32) -> usize { hit(1535); unsafe { crate::impls::CtlVctrnt32_Create(_a0, _a1) } }
unsafe extern "C" fn s1536(_a0: usize) -> i32 { hit(1536); unsafe { crate::impls::CtlVctrnt32_Count(_a0) } }
unsafe extern "C" fn s1537(_a0: usize, _a1: i32) { hit(1537); unsafe { crate::impls::CtlVctrnt32_SetCount(_a0, _a1) } }
unsafe extern "C" fn s1538(_a0: usize, _a1: i32) -> u32 { hit(1538); unsafe { crate::impls::CtlVctrnt32_Element(_a0, _a1) } }
unsafe extern "C" fn s1539(_a0: usize) -> usize { hit(1539); crate::trace::object(1539) }
unsafe extern "C" fn s1540(_a0: usize, _a1: i32) { hit(1540); crate::anim2::builder::push(_a0, _a1) }
unsafe extern "C" fn s1541(_a0: usize) -> usize { hit(1541); _a0 }
unsafe extern "C" fn s1542(_a0: usize) -> usize { hit(1542); _a0 }
unsafe extern "C" fn s1543(_a0: usize) -> usize { hit(1543); crate::anim2::builder::node(_a0, "CVectorCreateNode") }
unsafe extern "C" fn s1544(_a0: usize) -> i16 { hit(1544); crate::anim2::builder::get::<i16>(_a0, "m_inputValueXNodeIdx") }
unsafe extern "C" fn s1545(_a0: usize, _a1: i16) { hit(1545); crate::anim2::builder::set(_a0, "m_inputValueXNodeIdx", _a1) }
unsafe extern "C" fn s1546(_a0: usize) -> i16 { hit(1546); crate::anim2::builder::get::<i16>(_a0, "m_inputValueYNodeIdx") }
unsafe extern "C" fn s1547(_a0: usize, _a1: i16) { hit(1547); crate::anim2::builder::set(_a0, "m_inputValueYNodeIdx", _a1) }
unsafe extern "C" fn s1548(_a0: usize) -> i16 { hit(1548); crate::anim2::builder::get::<i16>(_a0, "m_inputValueZNodeIdx") }
unsafe extern "C" fn s1549(_a0: usize, _a1: i16) { hit(1549); crate::anim2::builder::set(_a0, "m_inputValueZNodeIdx", _a1) }
unsafe extern "C" fn s1550(_a0: usize) -> i16 { hit(1550); crate::anim2::builder::get::<i16>(_a0, "m_inputVectorValueNodeIdx") }
unsafe extern "C" fn s1551(_a0: usize, _a1: i16) { hit(1551); crate::anim2::builder::set(_a0, "m_inputVectorValueNodeIdx", _a1) }
unsafe extern "C" fn s1552(_a0: usize) -> usize { hit(1552); _a0 }
unsafe extern "C" fn s1553(_a0: usize) -> usize { hit(1553); _a0 }
unsafe extern "C" fn s1554(_a0: usize) -> usize { hit(1554); crate::anim2::builder::node(_a0, "CVectorInfoNode") }
unsafe extern "C" fn s1555(_a0: usize, _a1: i32) { hit(1555); crate::anim2::builder::set(_a0, "m_desiredInfo", _a1) }
unsafe extern "C" fn s1556(_a0: usize) -> i16 { hit(1556); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s1557(_a0: usize, _a1: i16) { hit(1557); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s1558(_a0: usize) -> usize { hit(1558); _a0 }
unsafe extern "C" fn s1559(_a0: usize) -> usize { hit(1559); _a0 }
unsafe extern "C" fn s1560(_a0: usize) -> usize { hit(1560); crate::anim2::builder::node(_a0, "CVectorNegateNode") }
unsafe extern "C" fn s1561(_a0: usize) -> i16 { hit(1561); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s1562(_a0: usize, _a1: i16) { hit(1562); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s1563(_a0: usize) -> usize { hit(1563); _a0 }
unsafe extern "C" fn s1564(_a0: usize) -> usize { hit(1564); _a0 }
unsafe extern "C" fn s1565(_a0: usize) -> usize { hit(1565); crate::anim2::builder::node(_a0, "CVelocityBasedSpeedScaleNode") }
unsafe extern "C" fn s1566(_a0: usize) -> i16 { hit(1566); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s1567(_a0: usize, _a1: i16) { hit(1567); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s1568(_a0: usize) -> f32 { hit(1568); crate::anim2::builder::get::<f32>(_a0, "m_defaultInputValue") }
unsafe extern "C" fn s1569(_a0: usize, _a1: f32) { hit(1569); crate::anim2::builder::set(_a0, "m_defaultInputValue", _a1) }
unsafe extern "C" fn s1570(_a0: usize) -> i16 { hit(1570); crate::anim2::builder::get::<i16>(_a0, "m_inputValueNodeIdx") }
unsafe extern "C" fn s1571(_a0: usize, _a1: i16) { hit(1571); crate::anim2::builder::set(_a0, "m_inputValueNodeIdx", _a1) }
unsafe extern "C" fn s1572(_a0: usize) -> usize { hit(1572); _a0 }
unsafe extern "C" fn s1573(_a0: usize) -> usize { hit(1573); _a0 }
unsafe extern "C" fn s1574(_a0: usize) -> usize { hit(1574); crate::anim2::builder::node(_a0, "CVelocityBlendNode") }
unsafe extern "C" fn s1575(_a0: usize) -> usize { hit(1575); crate::anim2::builder::part(_a0, "m_sourceNodeIndices") }
unsafe extern "C" fn s1576(_a0: usize) -> i16 { hit(1576); crate::anim2::builder::get::<i16>(_a0, "m_parameterValueNodeIdx") }
unsafe extern "C" fn s1577(_a0: usize, _a1: i16) { hit(1577); crate::anim2::builder::set(_a0, "m_parameterValueNodeIdx", _a1) }
unsafe extern "C" fn s1578(_a0: u32) -> usize { hit(1578); crate::trace::object(1578) }
unsafe extern "C" fn s1579(_a0: usize) { hit(1579);  }
unsafe extern "C" fn s1580(_a0: usize, _a1: usize, _a2: usize, _a3: i32) -> i32 { hit(1580); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1581(_a0: usize) { hit(1581);  }
unsafe extern "C" fn s1582(_a0: usize) { hit(1582);  }
unsafe extern "C" fn s1583(_a0: usize) { hit(1583);  }
unsafe extern "C" fn s1584(_a0: usize, _a1: f64) { hit(1584);  }
unsafe extern "C" fn s1585(_a0: usize) -> i32 { hit(1585); crate::state::get::<i32>(_a0, 40) }
unsafe extern "C" fn s1586(_a0: usize, _a1: i32) { hit(1586); crate::state::set(_a0, 40, _a1) }
unsafe extern "C" fn s1587(_a0: usize) -> f32 { hit(1587); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1588(_a0: usize) -> f32 { hit(1588); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1589(_a0: usize) -> i32 { hit(1589); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1590(_a0: usize) { hit(1590);  }
unsafe extern "C" fn s1591(_a0: usize) -> i32 { hit(1591); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1592(_a0: usize) -> i32 { hit(1592); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1593(_a0: usize, _a1: i32) { hit(1593);  }
unsafe extern "C" fn s1594(_a0: usize) -> i32 { hit(1594); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1595(_a0: usize) -> i32 { hit(1595); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1596(_a0: usize) { hit(1596);  }
unsafe extern "C" fn s1597(_a0: usize, _a1: usize) -> S_Sandbox_InteropData { hit(1597); crate::trace::text(0) }
unsafe extern "C" fn s1598(_a0: usize, _a1: usize) { hit(1598);  }
unsafe extern "C" fn s1599(_a0: usize) -> f32 { hit(1599); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1600(_a0: usize) -> f64 { hit(1600); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1601(_a0: usize) -> f64 { hit(1601); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1602(_a0: usize) -> i32 { hit(1602); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1603(_a0: usize) -> i32 { hit(1603); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1604(_a0: usize) -> i32 { hit(1604); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1605(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(1605); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1606() -> usize { hit(1606); crate::trace::object(1606) }
unsafe extern "C" fn s1607(_a0: usize) { hit(1607);  }
unsafe extern "C" fn s1608(_a0: usize) { hit(1608);  }
unsafe extern "C" fn s1609(_a0: usize) -> i32 { hit(1609); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1610(_a0: usize, _a1: usize, _a2: i64) { hit(1610);  }
unsafe extern "C" fn s1611(_a0: usize, _a1: usize) { hit(1611);  }
unsafe extern "C" fn s1612(_a0: usize, _a1: usize, _a2: i32, _a3: i32, _a4: i32, _a5: i32, _a6: i32, _a7: i32, _a8: usize, _a9: usize, _a10: i32, _a11: usize, _a12: i32) -> i32 { hit(1612); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1613(_a0: usize) -> usize { hit(1613); _a0 }
unsafe extern "C" fn s1614(_a0: usize) -> usize { hit(1614); _a0 }
unsafe extern "C" fn s1615(_a0: usize) -> usize { hit(1615); crate::anim2::builder::node(_a0, "CVirtualParameterBoneMaskNode") }
unsafe extern "C" fn s1616(_a0: usize) -> i16 { hit(1616); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s1617(_a0: usize, _a1: i16) { hit(1617); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s1618(_a0: usize) -> usize { hit(1618); _a0 }
unsafe extern "C" fn s1619(_a0: usize) -> usize { hit(1619); _a0 }
unsafe extern "C" fn s1620(_a0: usize) -> usize { hit(1620); crate::anim2::builder::node(_a0, "CVirtualParameterBoolNode") }
unsafe extern "C" fn s1621(_a0: usize) -> i16 { hit(1621); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s1622(_a0: usize, _a1: i16) { hit(1622); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s1623(_a0: usize) -> usize { hit(1623); _a0 }
unsafe extern "C" fn s1624(_a0: usize) -> usize { hit(1624); _a0 }
unsafe extern "C" fn s1625(_a0: usize) -> usize { hit(1625); crate::anim2::builder::node(_a0, "CVirtualParameterFloatNode") }
unsafe extern "C" fn s1626(_a0: usize) -> i16 { hit(1626); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s1627(_a0: usize, _a1: i16) { hit(1627); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s1628(_a0: usize) -> usize { hit(1628); _a0 }
unsafe extern "C" fn s1629(_a0: usize) -> usize { hit(1629); _a0 }
unsafe extern "C" fn s1630(_a0: usize) -> usize { hit(1630); crate::anim2::builder::node(_a0, "CVirtualParameterIDNode") }
unsafe extern "C" fn s1631(_a0: usize) -> i16 { hit(1631); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s1632(_a0: usize, _a1: i16) { hit(1632); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s1633(_a0: usize) -> usize { hit(1633); _a0 }
unsafe extern "C" fn s1634(_a0: usize) -> usize { hit(1634); _a0 }
unsafe extern "C" fn s1635(_a0: usize) -> usize { hit(1635); crate::anim2::builder::node(_a0, "CVirtualParameterTargetNode") }
unsafe extern "C" fn s1636(_a0: usize) -> i16 { hit(1636); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s1637(_a0: usize, _a1: i16) { hit(1637); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s1638(_a0: usize) -> usize { hit(1638); _a0 }
unsafe extern "C" fn s1639(_a0: usize) -> usize { hit(1639); _a0 }
unsafe extern "C" fn s1640(_a0: usize) -> usize { hit(1640); crate::anim2::builder::node(_a0, "CVirtualParameterVectorNode") }
unsafe extern "C" fn s1641(_a0: usize) -> i16 { hit(1641); crate::anim2::builder::get::<i16>(_a0, "m_childNodeIdx") }
unsafe extern "C" fn s1642(_a0: usize, _a1: i16) { hit(1642); crate::anim2::builder::set(_a0, "m_childNodeIdx", _a1) }
unsafe extern "C" fn s1643(_a0: usize) -> usize { hit(1643); _a0 }
unsafe extern "C" fn s1644(_a0: usize) -> usize { hit(1644); _a0 }
unsafe extern "C" fn s1645(_a0: usize) -> usize { hit(1645); crate::anim2::builder::node(_a0, "CZeroPoseNode") }
unsafe extern "C" fn s1646(_a0: usize) -> S_Sandbox_InteropData { hit(1646); crate::trace::text(0) }
unsafe extern "C" fn s1647(_a0: usize) -> S_Sandbox_InteropData { hit(1647); crate::trace::text(0) }
unsafe extern "C" fn s1648(_a0: usize) -> i64 { hit(1648); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1649(_a0: usize, _a1: usize) { hit(1649);  }
unsafe extern "C" fn s1650(_a0: usize) -> S_Sandbox_InteropData { hit(1650); crate::trace::text(0) }
unsafe extern "C" fn s1651(_a0: usize) -> S_Sandbox_InteropData { hit(1651); crate::trace::text(0) }
unsafe extern "C" fn s1652(_a0: usize, _a1: usize) { hit(1652);  }
unsafe extern "C" fn s1653(_a0: usize, _a1: f32) { hit(1653);  }
unsafe extern "C" fn s1654(_a0: usize, _a1: i32) { hit(1654);  }
unsafe extern "C" fn s1655(_a0: usize) -> S_Sandbox_InteropData { hit(1655); crate::trace::text(0) }
unsafe extern "C" fn s1656(_a0: usize) -> i32 { hit(1656); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1657(_a0: usize) { hit(1657);  }
unsafe extern "C" fn s1658(_a0: usize) -> i32 { hit(1658); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1659(_a0: usize) -> i32 { hit(1659); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1660(_a0: usize) -> f32 { hit(1660); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1661(_a0: usize) -> f32 { hit(1661); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1662(_a0: usize) -> S_Sandbox_InteropData { hit(1662); crate::trace::text(0) }
unsafe extern "C" fn s1663(_a0: usize) -> i64 { hit(1663); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1664(_a0: i32, _a1: i32, _a2: usize, _a3: usize) -> usize { hit(1664); crate::trace::object(1664) }
unsafe extern "C" fn s1665(_a0: usize) { hit(1665);  }
unsafe extern "C" fn s1666(_a0: usize, _a1: usize, _a2: usize, _a3: i32) { hit(1666); unsafe { crate::impls::DspInstance_ProcessChannel(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s1667(_a0: usize) -> usize { hit(1667); unsafe { crate::impls::EngineGlue_JsonToKeyValues3(_a0) } }
unsafe extern "C" fn s1668(_a0: usize) -> S_Sandbox_InteropData { hit(1668); crate::trace::text(0) }
unsafe extern "C" fn s1669(_a0: usize) -> S_Sandbox_InteropData { hit(1669); crate::trace::text(unsafe { crate::impls::EngineGlue_KeyValues3ToJson(_a0) }) }
unsafe extern "C" fn s1670(_a0: usize) -> usize { hit(1670); unsafe { crate::impls::EngineGlue_LoadKeyValues3(_a0) } }
unsafe extern "C" fn s1671(_a0: usize) -> u32 { hit(1671); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1672(_a0: u32) -> S_Sandbox_InteropData { hit(1672); crate::trace::text(0) }
unsafe extern "C" fn s1673(_a0: usize, _a1: usize, _a2: i32) { hit(1673);  }
unsafe extern "C" fn s1674(_a0: usize, _a1: usize, _a2: i32, _a3: usize) { hit(1674);  }
unsafe extern "C" fn s1675(_a0: usize, _a1: i32) { hit(1675);  }
unsafe extern "C" fn s1676(_a0: usize, _a1: usize) -> i32 { hit(1676); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1677(_a0: usize, _a1: usize) -> i32 { hit(1677); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1678(_a0: usize) -> i32 { hit(1678); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1679() -> u64 { hit(1679); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1680(_a0: S_Sandbox_InteropData) -> S_Sandbox_InteropData { hit(1680); crate::trace::text(unsafe { crate::impls::EngineGlue_ReadCompiledResourceFileJson(_a0) }) }
unsafe extern "C" fn s1681(_a0: usize, _a1: usize, _a2: i32, _a3: usize) -> usize { hit(1681); unsafe { crate::impls::EngineGlue_ReadCompiledResourceFileBlock(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s1682(_a0: usize) -> S_Sandbox_InteropData { hit(1682); crate::trace::text(unsafe { crate::impls::EngineGlue_ReadCompiledResourceFileJsonFromFilesystem(_a0) }) }
unsafe extern "C" fn s1683(_a0: i32) { hit(1683);  }
unsafe extern "C" fn s1684(_a0: usize) -> S_Sandbox_InteropData { hit(1684); crate::trace::text(0) }
unsafe extern "C" fn s1685(_a0: i32) { hit(1685);  }
unsafe extern "C" fn s1686(_a0: usize) { hit(1686);  }
unsafe extern "C" fn s1687(_a0: usize, _a1: usize) { hit(1687);  }
unsafe extern "C" fn s1688(_a0: usize, _a1: usize, _a2: usize) { hit(1688);  }
unsafe extern "C" fn s1689(_a0: i32, _a1: usize, _a2: usize) { hit(1689);  }
unsafe extern "C" fn s1690(_a0: usize, _a1: u64, _a2: usize, _a3: usize) { hit(1690);  }
unsafe extern "C" fn s1691(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize) -> S_Sandbox_InteropData { hit(1691); crate::trace::text(0) }
unsafe extern "C" fn s1692() -> S_Sandbox_InteropData { hit(1692); crate::trace::text(0) }
unsafe extern "C" fn s1693(_a0: i32) { hit(1693);  }
unsafe extern "C" fn s1694() -> usize { hit(1694); crate::trace::object(1694) }
unsafe extern "C" fn s1695() -> usize { hit(1695); crate::trace::object(1695) }
unsafe extern "C" fn s1696() { hit(1696);  }
unsafe extern "C" fn s1697() -> usize { hit(1697); crate::trace::object(1697) }
unsafe extern "C" fn s1698(_a0: i32, _a1: i32) -> usize { hit(1698); crate::trace::object(1698) }
unsafe extern "C" fn s1699(_a0: usize) { hit(1699);  }
unsafe extern "C" fn s1700(_a0: usize, _a1: usize, _a2: i64) -> i32 { hit(1700); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1701(_a0: usize, _a1: usize) -> i32 { hit(1701); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1702(_a0: usize, _a1: usize, _a2: i64) -> i32 { hit(1702); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1703(_a0: usize, _a1: usize, _a2: i64) -> i32 { hit(1703); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1704(_a0: usize, _a1: usize) -> i32 { hit(1704); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1705(_a0: usize, _a1: usize, _a2: i32, _a3: i64, _a4: i64) { hit(1705);  }
unsafe extern "C" fn s1706(_a0: usize, _a1: i32, _a2: i32, _a3: i32) { hit(1706);  }
unsafe extern "C" fn s1707(_a0: usize) { hit(1707);  }
unsafe extern "C" fn s1708(_a0: usize, _a1: i32, _a2: f32) { hit(1708);  }
unsafe extern "C" fn s1709(_a0: usize) { hit(1709);  }
unsafe extern "C" fn s1710(_a0: usize) { hit(1710);  }
unsafe extern "C" fn s1711(_a0: usize) { hit(1711);  }
unsafe extern "C" fn s1712(_a0: usize) { hit(1712);  }
unsafe extern "C" fn s1713(_a0: usize) { hit(1713);  }
unsafe extern "C" fn s1714(_a0: usize, _a1: usize) -> i32 { hit(1714); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1715(_a0: usize, _a1: usize) -> i32 { hit(1715); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1716(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(1716); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1717(_a0: usize, _a1: S_Sandbox_InteropData) -> i32 { hit(1717); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1718(_a0: usize, _a1: S_Sandbox_InteropData) -> i32 { hit(1718); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1719(_a0: usize, _a1: S_Sandbox_InteropData) -> i32 { hit(1719); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1720(_a0: usize, _a1: i32, _a2: i32, _a3: i32, _a4: i32) -> f32 { hit(1720); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1721(_a0: usize, _a1: i32, _a2: i32, _a3: i32, _a4: i32) -> f32 { hit(1721); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1722(_a0: usize, _a1: i32, _a2: i32, _a3: i32, _a4: i32) -> f32 { hit(1722); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1723(_a0: usize, _a1: i32, _a2: i32, _a3: i32) -> f32 { hit(1723); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1724(_a0: usize, _a1: i32, _a2: i32, _a3: i32) -> S_Vector3 { hit(1724); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1725(_a0: usize) -> i32 { hit(1725); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1726(_a0: usize) -> i32 { hit(1726); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1727(_a0: usize) -> i32 { hit(1727); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1728(_a0: usize, _a1: i32, _a2: i32, _a3: i32) { hit(1728);  }
unsafe extern "C" fn s1729(_a0: usize, _a1: usize, _a2: i32, _a3: i64, _a4: i32, _a5: i32, _a6: u32) -> i32 { hit(1729); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1730(_a0: usize) -> usize { hit(1730); crate::anim2::builder::part(_a0, "m_points") }
unsafe extern "C" fn s1731(_a0: usize) -> f32 { hit(1731); crate::anim2::builder::get::<f32>(_a0, "m_inTangent") }
unsafe extern "C" fn s1732(_a0: usize, _a1: f32) { hit(1732); crate::anim2::builder::set(_a0, "m_inTangent", _a1) }
unsafe extern "C" fn s1733(_a0: usize) -> f32 { hit(1733); crate::anim2::builder::get::<f32>(_a0, "m_outTangent") }
unsafe extern "C" fn s1734(_a0: usize, _a1: f32) { hit(1734); crate::anim2::builder::set(_a0, "m_outTangent", _a1) }
unsafe extern "C" fn s1735(_a0: usize) -> f32 { hit(1735); crate::anim2::builder::get::<f32>(_a0, "m_parameter") }
unsafe extern "C" fn s1736(_a0: usize, _a1: f32) { hit(1736); crate::anim2::builder::set(_a0, "m_parameter", _a1) }
unsafe extern "C" fn s1737(_a0: usize) -> f32 { hit(1737); crate::anim2::builder::get::<f32>(_a0, "m_value") }
unsafe extern "C" fn s1738(_a0: usize, _a1: f32) { hit(1738); crate::anim2::builder::set(_a0, "m_value", _a1) }
unsafe extern "C" fn s1739(_a0: usize) -> f32 { hit(1739); crate::anim2::builder::get::<f32>(_a0, "m_begin") }
unsafe extern "C" fn s1740(_a0: usize, _a1: f32) { hit(1740); crate::anim2::builder::set(_a0, "m_begin", _a1) }
unsafe extern "C" fn s1741(_a0: usize) -> f32 { hit(1741); crate::anim2::builder::get::<f32>(_a0, "m_end") }
unsafe extern "C" fn s1742(_a0: usize, _a1: f32) { hit(1742); crate::anim2::builder::set(_a0, "m_end", _a1) }
unsafe extern "C" fn s1743(_a0: usize) -> usize { hit(1743); crate::trace::object(1743) }
unsafe extern "C" fn s1744(_a0: usize, _a1: usize) { hit(1744);  }
unsafe extern "C" fn s1745(_a0: usize) { hit(1745);  }
unsafe extern "C" fn s1746(_a0: usize, _a1: usize) { hit(1746);  }
unsafe extern "C" fn s1747(_a0: usize) -> i32 { hit(1747); unsafe { crate::impls::Glue_Resources_IsAnonymousResource(_a0) } }
unsafe extern "C" fn s1748(_a0: usize, _a1: S_System_Guid) -> usize { hit(1748); unsafe { crate::impls::Glue_Resources_GetMaterial(_a0, _a1) } }
unsafe extern "C" fn s1749(_a0: usize, _a1: S_System_Guid, _a2: usize, _a3: usize) -> S_Sandbox_InteropData { hit(1749); crate::trace::text(0) }
unsafe extern "C" fn s1750(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize) -> S_Sandbox_InteropData { hit(1750); crate::trace::text(0) }
unsafe extern "C" fn s1751(_a0: usize, _a1: usize, _a2: usize, _a3: i32) -> i32 { hit(1751); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1752(_a0: usize, _a1: S_Sandbox_StringToken, _a2: usize, _a3: usize, _a4: usize) -> S_Sandbox_InteropData { hit(1752); crate::trace::text(0) }
unsafe extern "C" fn s1753() -> i32 { hit(1753); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1754() -> i32 { hit(1754); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1755(_a0: usize, _a1: usize, _a2: i32, _a3: i32) -> i32 { hit(1755); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1756() -> i32 { hit(1756); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1757(_a0: i32, _a1: i32) { hit(1757);  }
unsafe extern "C" fn s1758(_a0: usize, _a1: S_System_Guid) -> usize { hit(1758); unsafe { crate::impls::Glue_Resources_GetModel(_a0, _a1) } }
unsafe extern "C" fn s1759(_a0: usize) -> S_Sandbox_InteropData { hit(1759); crate::trace::text(unsafe { crate::impls::Glue_Resources_GetModelResourceName(_a0) }) }
unsafe extern "C" fn s1760(_a0: usize) -> i32 { hit(1760); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1761(_a0: usize, _a1: S_System_Guid) -> usize { hit(1761); unsafe { crate::impls::Glue_Resources_GetPhysics(_a0, _a1) } }
unsafe extern "C" fn s1762(_a0: usize, _a1: S_System_Guid) -> usize { hit(1762); unsafe { crate::impls::Glue_Resources_GetAnimationGraph(_a0, _a1) } }
unsafe extern "C" fn s1763(_a0: usize, _a1: S_System_Guid) -> usize { hit(1763); unsafe { crate::impls::Glue_Resources_GetAnimGraph2(_a0, _a1) } }
unsafe extern "C" fn s1764(_a0: usize, _a1: S_Sandbox_InteropData) -> usize { hit(1764); unsafe { crate::impls::Glue_Resources_CreateCompiledAnimGraph2(_a0, _a1) } }
unsafe extern "C" fn s1765(_a0: usize, _a1: usize, _a2: i32) -> usize { hit(1765); unsafe { crate::impls::Glue_Resources_CreateBuiltAnimGraph2(_a0, _a1, _a2) } }
unsafe extern "C" fn s1766(_a0: usize, _a1: S_System_Guid) -> usize { hit(1766); unsafe { crate::impls::Glue_Resources_GetAnimSkeleton(_a0, _a1) } }
unsafe extern "C" fn s1767(_a0: usize, _a1: S_System_Guid) -> usize { hit(1767); unsafe { crate::impls::Glue_Resources_GetAnimClip(_a0, _a1) } }
unsafe extern "C" fn s1768(_a0: usize) -> S_Sandbox_InteropData { hit(1768); crate::trace::text(unsafe { crate::impls::IAnimParameter_GetName(_a0) }) }
unsafe extern "C" fn s1769(_a0: usize) -> i64 { hit(1769); unsafe { crate::impls::IAnimParameter_GetParameterType(_a0) } }
unsafe extern "C" fn s1770(_a0: usize) -> S_NativeEngine_AnimVariant { hit(1770); unsafe { crate::impls::IAnimParameter_GetDefaultValue(_a0) } }
unsafe extern "C" fn s1771(_a0: usize) -> S_NativeEngine_AnimVariant { hit(1771); unsafe { crate::impls::IAnimParameter_GetMinValue(_a0) } }
unsafe extern "C" fn s1772(_a0: usize) -> S_NativeEngine_AnimVariant { hit(1772); unsafe { crate::impls::IAnimParameter_GetMaxValue(_a0) } }
unsafe extern "C" fn s1773(_a0: usize) -> i32 { hit(1773); unsafe { crate::impls::IAnimParameter_GetNumOptionNames(_a0) } }
unsafe extern "C" fn s1774(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(1774); crate::trace::text(unsafe { crate::impls::IAnimParameter_GetOptionName(_a0, _a1) }) }
unsafe extern "C" fn s1775(_a0: usize) -> S_Sandbox_InteropData { hit(1775); crate::trace::text(unsafe { crate::impls::nmPrmtrnstnc_GetName(_a0) }) }
unsafe extern "C" fn s1776(_a0: usize) -> S_NativeEngine_AnimVariant { hit(1776); unsafe { crate::impls::nmPrmtrnstnc_GetValue(_a0) } }
unsafe extern "C" fn s1777(_a0: usize) -> i64 { hit(1777); unsafe { crate::impls::nmPrmtrnstnc_GetParameterType(_a0) } }
unsafe extern "C" fn s1778(_a0: usize) -> i32 { hit(1778); unsafe { crate::impls::nmPrmtrnstnc_IsAutoReset(_a0) } }
unsafe extern "C" fn s1779(_a0: usize, _a1: usize) { hit(1779); unsafe { crate::impls::nmPrmtrnstnc_SetValue(_a0, _a1) } }
unsafe extern "C" fn s1780(_a0: usize) -> i32 { hit(1780); unsafe { crate::impls::nmPrmtrLst_Count(_a0) } }
unsafe extern "C" fn s1781(_a0: usize, _a1: i32) -> usize { hit(1781); unsafe { crate::impls::nmPrmtrLst_GetParameter(_a0, _a1) } }
unsafe extern "C" fn s1782(_a0: usize, _a1: usize) -> usize { hit(1782); unsafe { crate::impls::nmPrmtrLst_GetParameter_1(_a0, _a1) } }
unsafe extern "C" fn s1783(_a0: usize) { hit(1783);  }
unsafe extern "C" fn s1784(_a0: usize) -> i32 { hit(1784); 1 }
unsafe extern "C" fn s1785(_a0: usize) -> i32 { hit(1785); unsafe { crate::impls::IAnimationGraph_IsError(_a0) } }
unsafe extern "C" fn s1786(_a0: usize) -> i32 { hit(1786); unsafe { crate::impls::IAnimationGraph_IsStrongHandleLoaded(_a0) } }
unsafe extern "C" fn s1787(_a0: usize) -> usize { hit(1787); unsafe { crate::impls::IAnimationGraph_CopyStrongHandle(_a0) } }
unsafe extern "C" fn s1788(_a0: usize) -> usize { hit(1788); unsafe { crate::impls::IAnimationGraph_GetBindingPtr(_a0) } }
unsafe extern "C" fn s1789(_a0: usize) -> S_System_Guid { hit(1789); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1790(_a0: usize) -> S_Sandbox_InteropData { hit(1790); crate::trace::text(unsafe { crate::impls::IAnimationGraph_GetResourceName(_a0) }) }
unsafe extern "C" fn s1791(_a0: usize) -> usize { hit(1791); unsafe { crate::impls::IAnimationGraph_GetParameterList(_a0) } }
unsafe extern "C" fn s1792(_a0: usize) { hit(1792);  }
unsafe extern "C" fn s1793(_a0: usize) -> i32 { hit(1793); 1 }
unsafe extern "C" fn s1794(_a0: usize) -> i32 { hit(1794); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1795(_a0: usize) -> i32 { hit(1795); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1796(_a0: usize) -> usize { hit(1796); crate::trace::object(1796) }
unsafe extern "C" fn s1797(_a0: usize) -> usize { hit(1797); crate::trace::object(1797) }
unsafe extern "C" fn s1798(_a0: usize) -> S_System_Guid { hit(1798); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1799(_a0: usize) -> S_Sandbox_InteropData { hit(1799); crate::trace::text(unsafe { crate::impls::IMaterial2_GetName(_a0) }) }
unsafe extern "C" fn s1800(_a0: usize) -> usize { hit(1800); crate::trace::object(1800) }
unsafe extern "C" fn s1801(_a0: usize, _a1: S_Sandbox_StringToken, _a2: i32) -> i32 { hit(1801); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1802(_a0: usize, _a1: S_Sandbox_StringToken, _a2: i32) -> i32 { hit(1802); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1803(_a0: usize, _a1: S_Sandbox_StringToken, _a2: f32) -> f32 { hit(1803); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1804(_a0: usize, _a1: S_Sandbox_StringToken) -> S_Sandbox_InteropData { hit(1804); crate::trace::text(0) }
unsafe extern "C" fn s1805(_a0: usize) -> S_Sandbox_InteropData { hit(1805); crate::trace::text(0) }
unsafe extern "C" fn s1806(_a0: usize, _a1: usize) -> i32 { hit(1806); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1807(_a0: usize, _a1: usize, _a2: usize) { hit(1807);  }
unsafe extern "C" fn s1808(_a0: usize, _a1: usize, _a2: usize) -> S_Sandbox_InteropData { hit(1808); crate::trace::text(unsafe { crate::impls::IMaterial2_GetString(_a0, _a1, _a2) }) }
unsafe extern "C" fn s1809(_a0: usize, _a1: usize, _a2: usize) { hit(1809); unsafe { crate::impls::IMaterial2_Set_1(_a0, _a1, _a2) } }
unsafe extern "C" fn s1810(_a0: usize, _a1: usize) -> S_Vector4 { hit(1810); unsafe { crate::impls::IMaterial2_GetVector4(_a0, _a1) } }
unsafe extern "C" fn s1811(_a0: usize, _a1: i32) { hit(1811);  }
unsafe extern "C" fn s1812(_a0: usize) { hit(1812);  }
unsafe extern "C" fn s1813(_a0: usize) -> i32 { hit(1813); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1814(_a0: usize) { hit(1814);  }
unsafe extern "C" fn s1815(_a0: usize) { hit(1815);  }
unsafe extern "C" fn s1816(_a0: usize) -> i32 { hit(1816); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1817(_a0: usize, _a1: usize) { hit(1817);  }
unsafe extern "C" fn s1818(_a0: usize, _a1: usize) { hit(1818);  }
unsafe extern "C" fn s1819(_a0: usize, _a1: usize) { hit(1819); unsafe { crate::state::set_from::<S_Vector3>(_a0, 42, _a1) } }
unsafe extern "C" fn s1820(_a0: usize, _a1: usize) { hit(1820);  }
unsafe extern "C" fn s1821(_a0: usize) -> i32 { hit(1821); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1822(_a0: usize, _a1: i32) -> i32 { hit(1822); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1823(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(1823); crate::trace::text(0) }
unsafe extern "C" fn s1824(_a0: usize, _a1: i32) -> u32 { hit(1824); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1825(_a0: usize, _a1: i32) -> i32 { hit(1825); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1826(_a0: usize, _a1: usize) -> i32 { hit(1826); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1827(_a0: usize, _a1: usize) -> i32 { hit(1827); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1828(_a0: usize) -> i32 { hit(1828); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1829(_a0: usize, _a1: i32) -> i32 { hit(1829); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1830(_a0: usize, _a1: usize) { hit(1830);  }
unsafe extern "C" fn s1831(_a0: usize) -> S_Vector3 { hit(1831); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1832(_a0: usize) -> S_Vector3 { hit(1832); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1833(_a0: usize, _a1: S_Sandbox_StringToken) { hit(1833);  }
unsafe extern "C" fn s1834(_a0: usize) -> f32 { hit(1834); crate::state::get::<f32>(_a0, 43) }
unsafe extern "C" fn s1835(_a0: usize, _a1: f32) { hit(1835); crate::state::set(_a0, 43, _a1) }
unsafe extern "C" fn s1836(_a0: usize, _a1: f32) { hit(1836); crate::state::set(_a0, 44, _a1) }
unsafe extern "C" fn s1837(_a0: usize, _a1: f32) { hit(1837); crate::state::set(_a0, 45, _a1) }
unsafe extern "C" fn s1838(_a0: usize) -> i32 { hit(1838); crate::handles::related(_a0, "PhysicsWorld") }
unsafe extern "C" fn s1839(_a0: usize) -> i32 { hit(1839); unsafe { crate::impls::PhysSrfcPrprtyCn_GetSurfacePropCount(_a0) } }
unsafe extern "C" fn s1840(_a0: usize, _a1: i32) -> usize { hit(1840); unsafe { crate::impls::PhysSrfcPrprtyCn_GetSurfaceProperty(_a0, _a1) } }
unsafe extern "C" fn s1841(_a0: usize, _a1: usize, _a2: usize, _a3: usize) -> usize { hit(1841); unsafe { crate::impls::PhysSrfcPrprtyCn_AddProperty(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s1842(_a0: usize) -> i32 { hit(1842); crate::handles::related(_a0, "PhysicsWorld") }
unsafe extern "C" fn s1843(_a0: usize, _a1: f32) { hit(1843); unsafe { crate::impls::IPhysicsBody_SetGravityScale(_a0, _a1) } }
unsafe extern "C" fn s1844(_a0: usize) -> f32 { hit(1844); unsafe { crate::impls::IPhysicsBody_GetGravityScale(_a0) } }
unsafe extern "C" fn s1845(_a0: usize) -> i32 { hit(1845); unsafe { crate::impls::IPhysicsBody_IsGravityEnabled(_a0) } }
unsafe extern "C" fn s1846(_a0: usize, _a1: i32) { hit(1846); unsafe { crate::impls::IPhysicsBody_EnableGravity(_a0, _a1) } }
unsafe extern "C" fn s1847(_a0: usize, _a1: f32) { hit(1847); unsafe { crate::impls::IPhysicsBody_SetMass(_a0, _a1) } }
unsafe extern "C" fn s1848(_a0: usize) -> f32 { hit(1848); unsafe { crate::impls::IPhysicsBody_GetMass(_a0) } }
unsafe extern "C" fn s1849(_a0: usize) -> S_Vector3 { hit(1849); unsafe { crate::impls::IPhysicsBody_GetMassCenter(_a0) } }
unsafe extern "C" fn s1850(_a0: usize) -> S_Vector3 { hit(1850); unsafe { crate::impls::IPhysicsBody_GetLocalMassCenter(_a0) } }
unsafe extern "C" fn s1851(_a0: usize, _a1: usize) { hit(1851); unsafe { crate::impls::IPhysicsBody_SetLocalMassCenter(_a0, _a1) } }
unsafe extern "C" fn s1852(_a0: usize, _a1: i32) { hit(1852); unsafe { crate::impls::IPhysicsBody_SetOverrideMassCenter(_a0, _a1) } }
unsafe extern "C" fn s1853(_a0: usize) -> i32 { hit(1853); unsafe { crate::impls::IPhysicsBody_GetOverrideMassCenter(_a0) } }
unsafe extern "C" fn s1854(_a0: usize, _a1: usize) { hit(1854); unsafe { crate::impls::IPhysicsBody_SetPosition(_a0, _a1) } }
unsafe extern "C" fn s1855(_a0: usize) -> S_Vector3 { hit(1855); unsafe { crate::impls::IPhysicsBody_GetPosition(_a0) } }
unsafe extern "C" fn s1856(_a0: usize, _a1: usize) { hit(1856); unsafe { crate::impls::IPhysicsBody_SetOrientation(_a0, _a1) } }
unsafe extern "C" fn s1857(_a0: usize) -> S_Rotation { hit(1857); unsafe { crate::impls::IPhysicsBody_GetOrientation(_a0) } }
unsafe extern "C" fn s1858(_a0: usize, _a1: usize, _a2: usize) { hit(1858); unsafe { crate::impls::IPhysicsBody_SetTransform(_a0, _a1, _a2) } }
unsafe extern "C" fn s1859(_a0: usize) -> S_Transform { hit(1859); unsafe { crate::impls::IPhysicsBody_GetTransform(_a0) } }
unsafe extern "C" fn s1860(_a0: usize, _a1: usize) { hit(1860); unsafe { crate::impls::IPhysicsBody_SetLinearVelocity(_a0, _a1) } }
unsafe extern "C" fn s1861(_a0: usize) -> S_Vector3 { hit(1861); unsafe { crate::impls::IPhysicsBody_GetLinearVelocity(_a0) } }
unsafe extern "C" fn s1862(_a0: usize, _a1: usize) -> S_Vector3 { hit(1862); unsafe { crate::impls::IPhysicsBody_GetVelocityAtPoint(_a0, _a1) } }
unsafe extern "C" fn s1863(_a0: usize, _a1: usize) { hit(1863); unsafe { crate::impls::IPhysicsBody_AddLinearVelocity(_a0, _a1) } }
unsafe extern "C" fn s1864(_a0: usize, _a1: usize) { hit(1864); unsafe { crate::impls::IPhysicsBody_SetAngularVelocity(_a0, _a1) } }
unsafe extern "C" fn s1865(_a0: usize) -> S_Vector3 { hit(1865); unsafe { crate::impls::IPhysicsBody_GetAngularVelocity(_a0) } }
unsafe extern "C" fn s1866(_a0: usize) { hit(1866); unsafe { crate::impls::IPhysicsBody_Wake(_a0) } }
unsafe extern "C" fn s1867(_a0: usize) { hit(1867); unsafe { crate::impls::IPhysicsBody_Sleep(_a0) } }
unsafe extern "C" fn s1868(_a0: usize) -> i32 { hit(1868); unsafe { crate::impls::IPhysicsBody_IsSleeping(_a0) } }
unsafe extern "C" fn s1869(_a0: usize) { hit(1869); unsafe { crate::impls::IPhysicsBody_EnableAutoSleeping(_a0) } }
unsafe extern "C" fn s1870(_a0: usize) { hit(1870); unsafe { crate::impls::IPhysicsBody_DisableAutoSleeping(_a0) } }
unsafe extern "C" fn s1871(_a0: usize, _a1: f32) { hit(1871); unsafe { crate::impls::IPhysicsBody_SetSleepThreshold(_a0, _a1) } }
unsafe extern "C" fn s1872(_a0: usize) -> f32 { hit(1872); unsafe { crate::impls::IPhysicsBody_GetSleepThreshold(_a0) } }
unsafe extern "C" fn s1873(_a0: usize) { hit(1873); unsafe { crate::impls::IPhysicsBody_EnableTouchEvents(_a0) } }
unsafe extern "C" fn s1874(_a0: usize) { hit(1874); unsafe { crate::impls::IPhysicsBody_DisableTouchEvents(_a0) } }
unsafe extern "C" fn s1875(_a0: usize) -> i32 { hit(1875); unsafe { crate::impls::IPhysicsBody_IsTouchEventEnabled(_a0) } }
unsafe extern "C" fn s1876(_a0: usize) -> i64 { hit(1876); unsafe { crate::impls::IPhysicsBody_GetType(_a0) } }
unsafe extern "C" fn s1877(_a0: usize, _a1: i64) { hit(1877); unsafe { crate::impls::IPhysicsBody_SetType(_a0, _a1) } }
unsafe extern "C" fn s1878(_a0: usize) -> i32 { hit(1878); unsafe { crate::impls::IPhysicsBody_GetShapeCount(_a0) } }
unsafe extern "C" fn s1879(_a0: usize, _a1: i32) -> i32 { hit(1879); unsafe { crate::impls::IPhysicsBody_GetShape(_a0, _a1) } }
unsafe extern "C" fn s1880(_a0: usize, _a1: usize, _a2: f32, _a3: usize) -> i32 { hit(1880); unsafe { crate::impls::IPhysicsBody_AddSphereShape(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s1881(_a0: usize, _a1: usize, _a2: usize, _a3: f32, _a4: usize) -> i32 { hit(1881); unsafe { crate::impls::IPhysicsBody_AddCapsuleShape(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s1882(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize) -> i32 { hit(1882); unsafe { crate::impls::IPhysicsBody_AddBoxShape(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s1883(_a0: usize, _a1: usize, _a2: usize, _a3: i32, _a4: usize, _a5: usize) -> i32 { hit(1883); unsafe { crate::impls::IPhysicsBody_AddHullShape(_a0, _a1, _a2, _a3, _a4, _a5) } }
unsafe extern "C" fn s1884(_a0: usize, _a1: usize, _a2: usize, _a3: usize) -> i32 { hit(1884); unsafe { crate::impls::IPhysicsBody_AddHullShape_1(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s1885(_a0: usize, _a1: usize, _a2: usize, _a3: usize) -> i32 { hit(1885); unsafe { crate::impls::IPhysicsBody_AddHullShape_2(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s1886(_a0: usize, _a1: i32, _a2: usize, _a3: i32, _a4: usize, _a5: i32, _a6: usize) -> i32 { hit(1886); unsafe { crate::impls::IPhysicsBody_AddMeshShape(_a0, _a1, _a2, _a3, _a4, _a5, _a6) } }
unsafe extern "C" fn s1887(_a0: usize, _a1: usize, _a2: usize, _a3: i32, _a4: usize) -> i32 { hit(1887); unsafe { crate::impls::IPhysicsBody_AddMeshShape_1(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s1888(_a0: usize, _a1: usize, _a2: usize, _a3: i32, _a4: i32, _a5: f32, _a6: f32, _a7: i32, _a8: usize) -> i32 { hit(1888); unsafe { crate::impls::IPhysicsBody_AddHeightFieldShape(_a0, _a1, _a2, _a3, _a4, _a5, _a6, _a7, _a8) } }
unsafe extern "C" fn s1889(_a0: usize, _a1: usize, _a2: i32, _a3: f32, _a4: f32, _a5: usize) -> i32 { hit(1889); crate::handles::create(1889, "PhysicsShape", &[_a0, _a1, _a5]) }
unsafe extern "C" fn s1890(_a0: usize, _a1: usize) { hit(1890); unsafe { crate::impls::IPhysicsBody_RemoveShape(_a0, _a1) } }
unsafe extern "C" fn s1891(_a0: usize) { hit(1891); unsafe { crate::impls::IPhysicsBody_PurgeShapes(_a0) } }
unsafe extern "C" fn s1892(_a0: usize, _a1: usize) { hit(1892); unsafe { crate::impls::IPhysicsBody_ApplyLinearImpulse(_a0, _a1) } }
unsafe extern "C" fn s1893(_a0: usize, _a1: usize, _a2: usize) { hit(1893); unsafe { crate::impls::IPhysicsBody_ApplyLinearImpulseAtWorldSpace(_a0, _a1, _a2) } }
unsafe extern "C" fn s1894(_a0: usize, _a1: usize) { hit(1894); unsafe { crate::impls::IPhysicsBody_ApplyAngularImpulse(_a0, _a1) } }
unsafe extern "C" fn s1895(_a0: usize, _a1: usize) { hit(1895); unsafe { crate::impls::IPhysicsBody_ApplyForce(_a0, _a1) } }
unsafe extern "C" fn s1896(_a0: usize, _a1: usize, _a2: usize) { hit(1896); unsafe { crate::impls::IPhysicsBody_ApplyForceAt(_a0, _a1, _a2) } }
unsafe extern "C" fn s1897(_a0: usize, _a1: usize) { hit(1897); unsafe { crate::impls::IPhysicsBody_ApplyTorque(_a0, _a1) } }
unsafe extern "C" fn s1898(_a0: usize) { hit(1898); unsafe { crate::impls::IPhysicsBody_ClearForces(_a0) } }
unsafe extern "C" fn s1899(_a0: usize) { hit(1899); unsafe { crate::impls::IPhysicsBody_ClearTorque(_a0) } }
unsafe extern "C" fn s1900(_a0: usize) { hit(1900); unsafe { crate::impls::IPhysicsBody_Enable(_a0) } }
unsafe extern "C" fn s1901(_a0: usize) { hit(1901); unsafe { crate::impls::IPhysicsBody_Disable(_a0) } }
unsafe extern "C" fn s1902(_a0: usize) -> i32 { hit(1902); unsafe { crate::impls::IPhysicsBody_IsEnabled(_a0) } }
unsafe extern "C" fn s1903(_a0: usize) { hit(1903); unsafe { crate::impls::IPhysicsBody_BuildMass(_a0) } }
unsafe extern "C" fn s1904(_a0: usize, _a1: i32) -> i32 { hit(1904); unsafe { crate::impls::IPhysicsBody_SetMassUpdatesDeferred(_a0, _a1) } }
unsafe extern "C" fn s1905(_a0: usize, _a1: f32) { hit(1905); unsafe { crate::impls::IPhysicsBody_SetLinearDamping(_a0, _a1) } }
unsafe extern "C" fn s1906(_a0: usize) -> f32 { hit(1906); unsafe { crate::impls::IPhysicsBody_GetLinearDamping(_a0) } }
unsafe extern "C" fn s1907(_a0: usize, _a1: f32) { hit(1907); unsafe { crate::impls::IPhysicsBody_SetAngularDamping(_a0, _a1) } }
unsafe extern "C" fn s1908(_a0: usize) -> f32 { hit(1908); unsafe { crate::impls::IPhysicsBody_GetAngularDamping(_a0) } }
unsafe extern "C" fn s1909(_a0: usize) -> S_BBox { hit(1909); unsafe { crate::impls::IPhysicsBody_BuildBounds(_a0) } }
unsafe extern "C" fn s1910(_a0: usize) -> f32 { hit(1910); unsafe { crate::impls::IPhysicsBody_GetDensity(_a0) } }
unsafe extern "C" fn s1911(_a0: usize, _a1: usize) -> S_Vector3 { hit(1911); unsafe { crate::impls::IPhysicsBody_GetClosestPoint(_a0, _a1) } }
unsafe extern "C" fn s1912(_a0: usize, _a1: S_Sandbox_StringToken) { hit(1912); unsafe { crate::impls::IPhysicsBody_SetMaterialIndex(_a0, _a1) } }
unsafe extern "C" fn s1913(_a0: usize) -> i32 { hit(1913); crate::handles::related(_a0, "PhysAggregate") }
unsafe extern "C" fn s1914(_a0: usize, _a1: usize, _a2: usize, _a3: f32) { hit(1914); unsafe { crate::impls::IPhysicsBody_SetTargetTransform(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s1915(_a0: usize, _a1: usize, _a2: usize) -> i32 { hit(1915); unsafe { crate::impls::IPhysicsBody_CheckOverlap(_a0, _a1, _a2) } }
unsafe extern "C" fn s1916(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize) -> i32 { hit(1916); unsafe { crate::impls::IPhysicsBody_ComputePenetration(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s1917(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(1917); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s1918(_a0: usize) -> S_Vector3 { hit(1918); unsafe { crate::impls::IPhysicsBody_GetLocalInertiaVector(_a0) } }
unsafe extern "C" fn s1919(_a0: usize) -> S_Rotation { hit(1919); unsafe { crate::impls::IPhysicsBody_GetLocalInertiaOrientation(_a0) } }
unsafe extern "C" fn s1920(_a0: usize, _a1: usize, _a2: usize) { hit(1920); unsafe { crate::impls::IPhysicsBody_SetLocalInertia(_a0, _a1, _a2) } }
unsafe extern "C" fn s1921(_a0: usize) { hit(1921); unsafe { crate::impls::IPhysicsBody_ResetLocalInertia(_a0) } }
unsafe extern "C" fn s1922(_a0: usize) -> i32 { hit(1922); unsafe { crate::impls::IPhysicsBody_ManagedObject(_a0) } }
unsafe extern "C" fn s1923(_a0: usize, _a1: i32, _a2: i32, _a3: i32, _a4: i32, _a5: i32, _a6: i32) { hit(1923); unsafe { crate::impls::IPhysicsBody_SetMotionLocks(_a0, _a1, _a2, _a3, _a4, _a5, _a6) } }
unsafe extern "C" fn s1924(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(1924); unsafe { crate::impls::IPhysicsBody_IsTouching(_a0, _a1, _a2) } }
unsafe extern "C" fn s1925(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(1925); unsafe { crate::impls::IPhysicsBody_IsTouching_1(_a0, _a1, _a2) } }
unsafe extern "C" fn s1926(_a0: usize) { hit(1926);  }
unsafe extern "C" fn s1927(_a0: usize, _a1: i32) { hit(1927); unsafe { crate::impls::IPhysicsBody_SetBullet(_a0, _a1) } }
unsafe extern "C" fn s1928(_a0: usize, _a1: usize, _a2: usize, _a3: f32, _a4: f32, _a5: f32, _a6: usize, _a7: usize, _a8: f32) { hit(1928);  }
unsafe extern "C" fn s1929(_a0: usize, _a1: f32) { hit(1929); unsafe { crate::impls::IPhysicsBody_ScaleInertia(_a0, _a1) } }
unsafe extern "C" fn s1930(_a0: usize, _a1: i32) { hit(1930);  }
unsafe extern "C" fn s1931(_a0: usize) -> i32 { hit(1931); crate::handles::related(_a0, "PhysicsWorld") }
unsafe extern "C" fn s1932(_a0: usize) -> i32 { hit(1932); unsafe { crate::impls::IPhysicsJoint_GetBody1(_a0) } }
unsafe extern "C" fn s1933(_a0: usize) -> i32 { hit(1933); unsafe { crate::impls::IPhysicsJoint_GetBody2(_a0) } }
unsafe extern "C" fn s1934(_a0: usize, _a1: usize, _a2: usize) { hit(1934); unsafe { crate::impls::IPhysicsJoint_GetLocalFrameA(_a0, _a1, _a2) } }
unsafe extern "C" fn s1935(_a0: usize, _a1: usize, _a2: usize) { hit(1935); unsafe { crate::impls::IPhysicsJoint_GetLocalFrameB(_a0, _a1, _a2) } }
unsafe extern "C" fn s1936(_a0: usize, _a1: usize, _a2: usize) { hit(1936); unsafe { crate::impls::IPhysicsJoint_SetLocalFrameA(_a0, _a1, _a2) } }
unsafe extern "C" fn s1937(_a0: usize, _a1: usize, _a2: usize) { hit(1937); unsafe { crate::impls::IPhysicsJoint_SetLocalFrameB(_a0, _a1, _a2) } }
unsafe extern "C" fn s1938(_a0: usize, _a1: i32) { hit(1938); unsafe { crate::impls::IPhysicsJoint_SetEnableCollision(_a0, _a1) } }
unsafe extern "C" fn s1939(_a0: usize) -> i32 { hit(1939); unsafe { crate::impls::IPhysicsJoint_IsCollisionEnabled(_a0) } }
unsafe extern "C" fn s1940(_a0: usize) -> i64 { hit(1940); unsafe { crate::impls::IPhysicsJoint_GetType(_a0) } }
unsafe extern "C" fn s1941(_a0: usize, _a1: usize) { hit(1941); unsafe { crate::impls::IPhysicsJoint_SetLinearSpring(_a0, _a1) } }
unsafe extern "C" fn s1942(_a0: usize) -> S_Vector3 { hit(1942); unsafe { crate::impls::IPhysicsJoint_GetLinearSpring(_a0) } }
unsafe extern "C" fn s1943(_a0: usize, _a1: usize) { hit(1943); unsafe { crate::impls::IPhysicsJoint_SetAngularSpring(_a0, _a1) } }
unsafe extern "C" fn s1944(_a0: usize) -> S_Vector3 { hit(1944); unsafe { crate::impls::IPhysicsJoint_GetAngularSpring(_a0) } }
unsafe extern "C" fn s1945(_a0: usize, _a1: f32, _a2: f32) { hit(1945); unsafe { crate::impls::IPhysicsJoint_SetAngularMotor(_a0, _a1, _a2) } }
unsafe extern "C" fn s1946(_a0: usize, _a1: f32, _a2: f32) { hit(1946); unsafe { crate::impls::IPhysicsJoint_SetLinearMotor(_a0, _a1, _a2) } }
unsafe extern "C" fn s1947(_a0: usize, _a1: f32) { hit(1947); unsafe { crate::impls::IPhysicsJoint_SetMinLength(_a0, _a1) } }
unsafe extern "C" fn s1948(_a0: usize) -> f32 { hit(1948); unsafe { crate::impls::IPhysicsJoint_GetMinLength(_a0) } }
unsafe extern "C" fn s1949(_a0: usize, _a1: f32) { hit(1949); unsafe { crate::impls::IPhysicsJoint_SetMaxLength(_a0, _a1) } }
unsafe extern "C" fn s1950(_a0: usize) -> f32 { hit(1950); unsafe { crate::impls::IPhysicsJoint_GetMaxLength(_a0) } }
unsafe extern "C" fn s1951(_a0: usize, _a1: f32) { hit(1951); unsafe { crate::impls::IPhysicsJoint_SetMinForce(_a0, _a1) } }
unsafe extern "C" fn s1952(_a0: usize) -> f32 { hit(1952); unsafe { crate::impls::IPhysicsJoint_GetMinForce(_a0) } }
unsafe extern "C" fn s1953(_a0: usize, _a1: f32) { hit(1953); unsafe { crate::impls::IPhysicsJoint_SetMaxForce(_a0, _a1) } }
unsafe extern "C" fn s1954(_a0: usize) -> f32 { hit(1954); unsafe { crate::impls::IPhysicsJoint_GetMaxForce(_a0) } }
unsafe extern "C" fn s1955(_a0: usize, _a1: f32) { hit(1955); unsafe { crate::impls::IPhysicsJoint_SetFriction(_a0, _a1) } }
unsafe extern "C" fn s1956(_a0: usize, _a1: f32) { hit(1956); unsafe { crate::impls::IPhysicsJoint_SetSwingLimit(_a0, _a1) } }
unsafe extern "C" fn s1957(_a0: usize, _a1: i32) { hit(1957); unsafe { crate::impls::IPhysicsJoint_SetSwingLimitEnabled(_a0, _a1) } }
unsafe extern "C" fn s1958(_a0: usize, _a1: f32, _a2: f32) { hit(1958); unsafe { crate::impls::IPhysicsJoint_SetTwistLimits(_a0, _a1, _a2) } }
unsafe extern "C" fn s1959(_a0: usize, _a1: i32) { hit(1959); unsafe { crate::impls::IPhysicsJoint_SetTwistLimitEnabled(_a0, _a1) } }
unsafe extern "C" fn s1960(_a0: usize, _a1: f32, _a2: f32) { hit(1960); unsafe { crate::impls::IPhysicsJoint_SetLinearLimits(_a0, _a1, _a2) } }
unsafe extern "C" fn s1961(_a0: usize, _a1: i32) { hit(1961); unsafe { crate::impls::IPhysicsJoint_SetLinearLimitEnabled(_a0, _a1) } }
unsafe extern "C" fn s1962(_a0: usize) -> f32 { hit(1962); unsafe { crate::impls::IPhysicsJoint_GetAngle(_a0) } }
unsafe extern "C" fn s1963(_a0: usize) -> f32 { hit(1963); unsafe { crate::impls::IPhysicsJoint_GetLinearImpulse(_a0) } }
unsafe extern "C" fn s1964(_a0: usize) -> f32 { hit(1964); unsafe { crate::impls::IPhysicsJoint_GetAngularImpulse(_a0) } }
unsafe extern "C" fn s1965(_a0: usize) -> f32 { hit(1965); unsafe { crate::impls::IPhysicsJoint_GetMaxLinearImpulse(_a0) } }
unsafe extern "C" fn s1966(_a0: usize) -> f32 { hit(1966); unsafe { crate::impls::IPhysicsJoint_GetMaxAngularImpulse(_a0) } }
unsafe extern "C" fn s1967(_a0: usize, _a1: f32) { hit(1967); unsafe { crate::impls::IPhysicsJoint_SetMaxLinearImpulse(_a0, _a1) } }
unsafe extern "C" fn s1968(_a0: usize, _a1: f32) { hit(1968); unsafe { crate::impls::IPhysicsJoint_SetMaxAngularImpulse(_a0, _a1) } }
unsafe extern "C" fn s1969(_a0: usize, _a1: usize, _a2: f32) { hit(1969); unsafe { crate::impls::IPhysicsJoint_SetMotorVelocity(_a0, _a1, _a2) } }
unsafe extern "C" fn s1970(_a0: usize, _a1: usize, _a2: f32, _a3: f32) { hit(1970); unsafe { crate::impls::IPhysicsJoint_SetTargetRotation(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s1971(_a0: usize, _a1: usize) { hit(1971); unsafe { crate::impls::IPhysicsJoint_Motor_SetLinearVelocity(_a0, _a1) } }
unsafe extern "C" fn s1972(_a0: usize, _a1: usize) { hit(1972); unsafe { crate::impls::IPhysicsJoint_Motor_SetAngularVelocity(_a0, _a1) } }
unsafe extern "C" fn s1973(_a0: usize, _a1: f32) { hit(1973); unsafe { crate::impls::IPhysicsJoint_Motor_SetMaxVelocityForce(_a0, _a1) } }
unsafe extern "C" fn s1974(_a0: usize, _a1: f32) { hit(1974); unsafe { crate::impls::IPhysicsJoint_Motor_SetMaxVelocityTorque(_a0, _a1) } }
unsafe extern "C" fn s1975(_a0: usize, _a1: f32) { hit(1975); unsafe { crate::impls::IPhysicsJoint_Motor_SetLinearHertz(_a0, _a1) } }
unsafe extern "C" fn s1976(_a0: usize, _a1: f32) { hit(1976); unsafe { crate::impls::IPhysicsJoint_Motor_SetLinearDampingRatio(_a0, _a1) } }
unsafe extern "C" fn s1977(_a0: usize, _a1: f32) { hit(1977); unsafe { crate::impls::IPhysicsJoint_Motor_SetAngularHertz(_a0, _a1) } }
unsafe extern "C" fn s1978(_a0: usize, _a1: f32) { hit(1978); unsafe { crate::impls::IPhysicsJoint_Motor_SetAngularDampingRatio(_a0, _a1) } }
unsafe extern "C" fn s1979(_a0: usize, _a1: f32) { hit(1979); unsafe { crate::impls::IPhysicsJoint_Motor_SetMaxSpringForce(_a0, _a1) } }
unsafe extern "C" fn s1980(_a0: usize, _a1: f32) { hit(1980); unsafe { crate::impls::IPhysicsJoint_Motor_SetMaxSpringTorque(_a0, _a1) } }
unsafe extern "C" fn s1981(_a0: usize) -> S_Vector3 { hit(1981); unsafe { crate::impls::IPhysicsJoint_Motor_GetLinearVelocity(_a0) } }
unsafe extern "C" fn s1982(_a0: usize) -> S_Vector3 { hit(1982); unsafe { crate::impls::IPhysicsJoint_Motor_GetAngularVelocity(_a0) } }
unsafe extern "C" fn s1983(_a0: usize) -> f32 { hit(1983); unsafe { crate::impls::IPhysicsJoint_Motor_GetMaxVelocityForce(_a0) } }
unsafe extern "C" fn s1984(_a0: usize) -> f32 { hit(1984); unsafe { crate::impls::IPhysicsJoint_Motor_GetMaxVelocityTorque(_a0) } }
unsafe extern "C" fn s1985(_a0: usize) -> f32 { hit(1985); unsafe { crate::impls::IPhysicsJoint_Motor_GetLinearHertz(_a0) } }
unsafe extern "C" fn s1986(_a0: usize) -> f32 { hit(1986); unsafe { crate::impls::IPhysicsJoint_Motor_GetLinearDampingRatio(_a0) } }
unsafe extern "C" fn s1987(_a0: usize) -> f32 { hit(1987); unsafe { crate::impls::IPhysicsJoint_Motor_GetAngularHertz(_a0) } }
unsafe extern "C" fn s1988(_a0: usize) -> f32 { hit(1988); unsafe { crate::impls::IPhysicsJoint_Motor_GetAngularDampingRatio(_a0) } }
unsafe extern "C" fn s1989(_a0: usize) -> f32 { hit(1989); unsafe { crate::impls::IPhysicsJoint_Motor_GetMaxSpringForce(_a0) } }
unsafe extern "C" fn s1990(_a0: usize) -> f32 { hit(1990); unsafe { crate::impls::IPhysicsJoint_Motor_GetMaxSpringTorque(_a0) } }
unsafe extern "C" fn s1991(_a0: usize, _a1: i32) { hit(1991); unsafe { crate::impls::IPhysicsJoint_Wheel_EnableSuspension(_a0, _a1) } }
unsafe extern "C" fn s1992(_a0: usize) -> i32 { hit(1992); unsafe { crate::impls::IPhysicsJoint_Wheel_IsSuspensionEnabled(_a0) } }
unsafe extern "C" fn s1993(_a0: usize, _a1: f32) { hit(1993); unsafe { crate::impls::IPhysicsJoint_Wheel_SetSuspensionHertz(_a0, _a1) } }
unsafe extern "C" fn s1994(_a0: usize) -> f32 { hit(1994); unsafe { crate::impls::IPhysicsJoint_Wheel_GetSuspensionHertz(_a0) } }
unsafe extern "C" fn s1995(_a0: usize, _a1: f32) { hit(1995); unsafe { crate::impls::IPhysicsJoint_Wheel_SetSuspensionDampingRatio(_a0, _a1) } }
unsafe extern "C" fn s1996(_a0: usize) -> f32 { hit(1996); unsafe { crate::impls::IPhysicsJoint_Wheel_GetSuspensionDampingRatio(_a0) } }
unsafe extern "C" fn s1997(_a0: usize, _a1: i32) { hit(1997); unsafe { crate::impls::IPhysicsJoint_Wheel_EnableSuspensionLimit(_a0, _a1) } }
unsafe extern "C" fn s1998(_a0: usize) -> i32 { hit(1998); unsafe { crate::impls::IPhysicsJoint_Wheel_IsSuspensionLimitEnabled(_a0) } }
unsafe extern "C" fn s1999(_a0: usize) -> f32 { hit(1999); unsafe { crate::impls::IPhysicsJoint_Wheel_GetLowerSuspensionLimit(_a0) } }
unsafe extern "C" fn s2000(_a0: usize) -> f32 { hit(2000); unsafe { crate::impls::IPhysicsJoint_Wheel_GetUpperSuspensionLimit(_a0) } }
unsafe extern "C" fn s2001(_a0: usize, _a1: f32, _a2: f32) { hit(2001); unsafe { crate::impls::IPhysicsJoint_Wheel_SetSuspensionLimits(_a0, _a1, _a2) } }
unsafe extern "C" fn s2002(_a0: usize, _a1: i32) { hit(2002); unsafe { crate::impls::IPhysicsJoint_Wheel_EnableSpinMotor(_a0, _a1) } }
unsafe extern "C" fn s2003(_a0: usize) -> i32 { hit(2003); unsafe { crate::impls::IPhysicsJoint_Wheel_IsSpinMotorEnabled(_a0) } }
unsafe extern "C" fn s2004(_a0: usize, _a1: f32) { hit(2004); unsafe { crate::impls::IPhysicsJoint_Wheel_SetSpinMotorSpeed(_a0, _a1) } }
unsafe extern "C" fn s2005(_a0: usize) -> f32 { hit(2005); unsafe { crate::impls::IPhysicsJoint_Wheel_GetSpinMotorSpeed(_a0) } }
unsafe extern "C" fn s2006(_a0: usize, _a1: f32) { hit(2006); unsafe { crate::impls::IPhysicsJoint_Wheel_SetMaxSpinTorque(_a0, _a1) } }
unsafe extern "C" fn s2007(_a0: usize) -> f32 { hit(2007); unsafe { crate::impls::IPhysicsJoint_Wheel_GetMaxSpinTorque(_a0) } }
unsafe extern "C" fn s2008(_a0: usize, _a1: i32) { hit(2008); unsafe { crate::impls::IPhysicsJoint_Wheel_EnableSteering(_a0, _a1) } }
unsafe extern "C" fn s2009(_a0: usize) -> i32 { hit(2009); unsafe { crate::impls::IPhysicsJoint_Wheel_IsSteeringEnabled(_a0) } }
unsafe extern "C" fn s2010(_a0: usize, _a1: f32) { hit(2010); unsafe { crate::impls::IPhysicsJoint_Wheel_SetSteeringHertz(_a0, _a1) } }
unsafe extern "C" fn s2011(_a0: usize) -> f32 { hit(2011); unsafe { crate::impls::IPhysicsJoint_Wheel_GetSteeringHertz(_a0) } }
unsafe extern "C" fn s2012(_a0: usize, _a1: f32) { hit(2012); unsafe { crate::impls::IPhysicsJoint_Wheel_SetSteeringDampingRatio(_a0, _a1) } }
unsafe extern "C" fn s2013(_a0: usize) -> f32 { hit(2013); unsafe { crate::impls::IPhysicsJoint_Wheel_GetSteeringDampingRatio(_a0) } }
unsafe extern "C" fn s2014(_a0: usize, _a1: f32) { hit(2014); unsafe { crate::impls::IPhysicsJoint_Wheel_SetMaxSteeringTorque(_a0, _a1) } }
unsafe extern "C" fn s2015(_a0: usize) -> f32 { hit(2015); unsafe { crate::impls::IPhysicsJoint_Wheel_GetMaxSteeringTorque(_a0) } }
unsafe extern "C" fn s2016(_a0: usize, _a1: i32) { hit(2016); unsafe { crate::impls::IPhysicsJoint_Wheel_EnableSteeringLimit(_a0, _a1) } }
unsafe extern "C" fn s2017(_a0: usize) -> i32 { hit(2017); unsafe { crate::impls::IPhysicsJoint_Wheel_IsSteeringLimitEnabled(_a0) } }
unsafe extern "C" fn s2018(_a0: usize) -> f32 { hit(2018); unsafe { crate::impls::IPhysicsJoint_Wheel_GetLowerSteeringLimit(_a0) } }
unsafe extern "C" fn s2019(_a0: usize) -> f32 { hit(2019); unsafe { crate::impls::IPhysicsJoint_Wheel_GetUpperSteeringLimit(_a0) } }
unsafe extern "C" fn s2020(_a0: usize, _a1: f32, _a2: f32) { hit(2020); unsafe { crate::impls::IPhysicsJoint_Wheel_SetSteeringLimits(_a0, _a1, _a2) } }
unsafe extern "C" fn s2021(_a0: usize, _a1: f32) { hit(2021); unsafe { crate::impls::IPhysicsJoint_Wheel_SetTargetSteeringAngle(_a0, _a1) } }
unsafe extern "C" fn s2022(_a0: usize) -> f32 { hit(2022); unsafe { crate::impls::IPhysicsJoint_Wheel_GetTargetSteeringAngle(_a0) } }
unsafe extern "C" fn s2023(_a0: usize) -> f32 { hit(2023); unsafe { crate::impls::IPhysicsJoint_Wheel_GetSpinSpeed(_a0) } }
unsafe extern "C" fn s2024(_a0: usize) -> f32 { hit(2024); unsafe { crate::impls::IPhysicsJoint_Wheel_GetSpinTorque(_a0) } }
unsafe extern "C" fn s2025(_a0: usize) -> f32 { hit(2025); unsafe { crate::impls::IPhysicsJoint_Wheel_GetSteeringAngle(_a0) } }
unsafe extern "C" fn s2026(_a0: usize) -> f32 { hit(2026); unsafe { crate::impls::IPhysicsJoint_Wheel_GetSteeringTorque(_a0) } }
unsafe extern "C" fn s2027(_a0: usize, _a1: f32) { hit(2027); unsafe { crate::impls::IPhysicsJoint_Parallel_SetHertz(_a0, _a1) } }
unsafe extern "C" fn s2028(_a0: usize) -> f32 { hit(2028); unsafe { crate::impls::IPhysicsJoint_Parallel_GetHertz(_a0) } }
unsafe extern "C" fn s2029(_a0: usize, _a1: f32) { hit(2029); unsafe { crate::impls::IPhysicsJoint_Parallel_SetDampingRatio(_a0, _a1) } }
unsafe extern "C" fn s2030(_a0: usize) -> f32 { hit(2030); unsafe { crate::impls::IPhysicsJoint_Parallel_GetDampingRatio(_a0) } }
unsafe extern "C" fn s2031(_a0: usize, _a1: f32) { hit(2031); unsafe { crate::impls::IPhysicsJoint_Parallel_SetMaxTorque(_a0, _a1) } }
unsafe extern "C" fn s2032(_a0: usize) -> f32 { hit(2032); unsafe { crate::impls::IPhysicsJoint_Parallel_GetMaxTorque(_a0) } }
unsafe extern "C" fn s2033(_a0: usize, _a1: u8) { hit(2033); unsafe { crate::impls::IPhysicsShape_AddCollisionFunctionMask(_a0, _a1) } }
unsafe extern "C" fn s2034(_a0: usize, _a1: u8) { hit(2034); unsafe { crate::impls::IPhysicsShape_RemoveCollisionFunctionMask(_a0, _a1) } }
unsafe extern "C" fn s2035(_a0: usize) -> u8 { hit(2035); unsafe { crate::impls::IPhysicsShape_GetCollisionFunctionMask(_a0) } }
unsafe extern "C" fn s2036(_a0: usize, _a1: u32) -> i32 { hit(2036); unsafe { crate::impls::IPhysicsShape_HasTag(_a0, _a1) } }
unsafe extern "C" fn s2037(_a0: usize, _a1: u32) -> i32 { hit(2037); unsafe { crate::impls::IPhysicsShape_AddTag(_a0, _a1) } }
unsafe extern "C" fn s2038(_a0: usize, _a1: u32) -> i32 { hit(2038); unsafe { crate::impls::IPhysicsShape_RemoveTag(_a0, _a1) } }
unsafe extern "C" fn s2039(_a0: usize) -> i32 { hit(2039); unsafe { crate::impls::IPhysicsShape_ClearTags(_a0) } }
unsafe extern "C" fn s2040(_a0: usize) -> i32 { hit(2040); crate::handles::related(_a0, "PhysicsBody") }
unsafe extern "C" fn s2041(_a0: usize, _a1: S_Sandbox_StringToken) { hit(2041); unsafe { crate::impls::IPhysicsShape_SetMaterialIndex(_a0, _a1) } }
unsafe extern "C" fn s2042(_a0: usize, _a1: i32, _a2: i32) { hit(2042); unsafe { crate::impls::IPhysicsShape_SetSurfaceIndex(_a0, _a1, _a2) } }
unsafe extern "C" fn s2043(_a0: usize) -> S_Sandbox_InteropData { hit(2043); crate::trace::text(unsafe { crate::impls::IPhysicsShape_GetMaterialName(_a0) }) }
unsafe extern "C" fn s2044(_a0: usize) -> i64 { hit(2044); unsafe { crate::impls::IPhysicsShape_GetType(_a0) } }
unsafe extern "C" fn s2045(_a0: usize, _a1: i32, _a2: usize, _a3: i32, _a4: usize) { hit(2045); unsafe { crate::impls::IPhysicsShape_UpdateMeshShape(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2046(_a0: usize, _a1: usize, _a2: usize, _a3: i32, _a4: i32, _a5: i32, _a6: i32, _a7: f32, _a8: f32) { hit(2046);  }
unsafe extern "C" fn s2047(_a0: usize, _a1: usize, _a2: f32) { hit(2047); unsafe { crate::impls::IPhysicsShape_UpdateSphereShape(_a0, _a1, _a2) } }
unsafe extern "C" fn s2048(_a0: usize, _a1: usize, _a2: usize, _a3: f32) { hit(2048); unsafe { crate::impls::IPhysicsShape_UpdateCapsuleShape(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s2049(_a0: usize, _a1: usize, _a2: usize, _a3: i32, _a4: usize) { hit(2049); unsafe { crate::impls::IPhysicsShape_UpdateHullShape(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2050(_a0: usize) -> i32 { hit(2050); unsafe { crate::impls::IPhysicsShape_ManagedObject(_a0) } }
unsafe extern "C" fn s2051(_a0: usize, _a1: i32) { hit(2051); unsafe { crate::impls::IPhysicsShape_SetTrigger(_a0, _a1) } }
unsafe extern "C" fn s2052(_a0: usize) -> i32 { hit(2052); unsafe { crate::impls::IPhysicsShape_IsTrigger(_a0) } }
unsafe extern "C" fn s2053(_a0: usize, _a1: usize, _a2: usize) { hit(2053); unsafe { crate::impls::IPhysicsShape_GetTriangulation(_a0, _a1, _a2) } }
unsafe extern "C" fn s2054(_a0: usize, _a1: usize, _a2: usize, _a3: usize) { hit(2054);  }
unsafe extern "C" fn s2055(_a0: usize, _a1: usize) { hit(2055);  }
unsafe extern "C" fn s2056(_a0: usize) -> S_Sandbox_Sphere { hit(2056); unsafe { crate::impls::IPhysicsShape_AsSphere(_a0) } }
unsafe extern "C" fn s2057(_a0: usize) -> S_Capsule { hit(2057); unsafe { crate::impls::IPhysicsShape_AsCapsule(_a0) } }
unsafe extern "C" fn s2058(_a0: usize, _a1: usize, _a2: usize, _a3: usize) { hit(2058); unsafe { crate::impls::IPhysicsShape_UpdateBoxShape(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s2059(_a0: usize, _a1: f32) { hit(2059); unsafe { crate::impls::IPhysicsShape_SetFriction(_a0, _a1) } }
unsafe extern "C" fn s2060(_a0: usize) -> f32 { hit(2060); unsafe { crate::impls::IPhysicsShape_GetFriction(_a0) } }
unsafe extern "C" fn s2061(_a0: usize, _a1: usize) { hit(2061); unsafe { crate::impls::IPhysicsShape_SetLocalVelocity(_a0, _a1) } }
unsafe extern "C" fn s2062(_a0: usize) -> S_Vector3 { hit(2062); unsafe { crate::impls::IPhysicsShape_GetLocalVelocity(_a0) } }
unsafe extern "C" fn s2063(_a0: usize, _a1: f32) { hit(2063); unsafe { crate::impls::IPhysicsShape_SetElasticity(_a0, _a1) } }
unsafe extern "C" fn s2064(_a0: usize, _a1: f32) { hit(2064); unsafe { crate::impls::IPhysicsShape_SetRollingResistance(_a0, _a1) } }
unsafe extern "C" fn s2065(_a0: usize, _a1: i32) { hit(2065); unsafe { crate::impls::IPhysicsShape_SetIgnoreTraces(_a0, _a1) } }
unsafe extern "C" fn s2066(_a0: usize, _a1: i32) { hit(2066); unsafe { crate::impls::IPhysicsShape_SetHasNoMass(_a0, _a1) } }
unsafe extern "C" fn s2067(_a0: usize) -> S_BBox { hit(2067); unsafe { crate::impls::IPhysicsShape_BuildBounds(_a0) } }
unsafe extern "C" fn s2068(_a0: usize) -> S_BBox { hit(2068); unsafe { crate::impls::IPhysicsShape_LocalBounds(_a0) } }
unsafe extern "C" fn s2069(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(2069); unsafe { crate::impls::IPhysicsShape_IsTouching(_a0, _a1, _a2) } }
unsafe extern "C" fn s2070(_a0: usize) { hit(2070);  }
unsafe extern "C" fn s2071(_a0: usize) -> i32 { hit(2071); unsafe { crate::impls::IPhysicsWorld_AddBody(_a0) } }
unsafe extern "C" fn s2072(_a0: usize, _a1: usize) -> i32 { hit(2072); unsafe { crate::impls::IPhysicsWorld_AddBody_1(_a0, _a1) } }
unsafe extern "C" fn s2073(_a0: usize, _a1: usize) { hit(2073); unsafe { crate::impls::IPhysicsWorld_RemoveBody(_a0, _a1) } }
unsafe extern "C" fn s2074(_a0: usize) -> i32 { hit(2074); unsafe { crate::impls::IPhysicsWorld_GetWorldReferenceBody(_a0) } }
unsafe extern "C" fn s2075(_a0: usize, _a1: usize) { hit(2075); unsafe { crate::impls::IPhysicsWorld_SetWorldReferenceBody(_a0, _a1) } }
unsafe extern "C" fn s2076(_a0: usize, _a1: usize) { hit(2076); unsafe { crate::impls::IPhysicsWorld_RemoveJoint(_a0, _a1) } }
unsafe extern "C" fn s2077(_a0: usize, _a1: usize) { hit(2077); unsafe { crate::impls::IPhysicsWorld_SetGravity(_a0, _a1) } }
unsafe extern "C" fn s2078(_a0: usize) -> S_Vector3 { hit(2078); unsafe { crate::impls::IPhysicsWorld_GetGravity(_a0) } }
unsafe extern "C" fn s2079(_a0: usize, _a1: i64) { hit(2079); unsafe { crate::impls::IPhysicsWorld_SetSimulation(_a0, _a1) } }
unsafe extern "C" fn s2080(_a0: usize) -> i64 { hit(2080); unsafe { crate::impls::IPhysicsWorld_GetSimulation(_a0) } }
unsafe extern "C" fn s2081(_a0: usize) { hit(2081); unsafe { crate::impls::IPhysicsWorld_EnableSleeping(_a0) } }
unsafe extern "C" fn s2082(_a0: usize) { hit(2082); unsafe { crate::impls::IPhysicsWorld_DisableSleeping(_a0) } }
unsafe extern "C" fn s2083(_a0: usize) -> i32 { hit(2083); unsafe { crate::impls::IPhysicsWorld_IsSleepingEnabled(_a0) } }
unsafe extern "C" fn s2084(_a0: usize, _a1: f32) { hit(2084); unsafe { crate::impls::IPhysicsWorld_SetMaximumLinearSpeed(_a0, _a1) } }
unsafe extern "C" fn s2085(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize) -> i32 { hit(2085); unsafe { crate::impls::IPhysicsWorld_AddWeldJoint(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2086(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize) -> i32 { hit(2086); unsafe { crate::impls::IPhysicsWorld_AddSpringJoint(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2087(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize) -> i32 { hit(2087); unsafe { crate::impls::IPhysicsWorld_AddRevoluteJoint(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2088(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize) -> i32 { hit(2088); unsafe { crate::impls::IPhysicsWorld_AddPrismaticJoint(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2089(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize) -> i32 { hit(2089); unsafe { crate::impls::IPhysicsWorld_AddSphericalJoint(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2090(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize) -> i32 { hit(2090); unsafe { crate::impls::IPhysicsWorld_AddMotorJoint(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2091(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize) -> i32 { hit(2091); unsafe { crate::impls::IPhysicsWorld_AddWheelJoint(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2092(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize) -> i32 { hit(2092); unsafe { crate::impls::IPhysicsWorld_AddParallelJoint(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2093(_a0: usize, _a1: usize, _a2: usize) -> i32 { hit(2093); unsafe { crate::impls::IPhysicsWorld_AddFilterJoint(_a0, _a1, _a2) } }
unsafe extern "C" fn s2094(_a0: usize, _a1: usize) { hit(2094); unsafe { crate::impls::IPhysicsWorld_SetCollisionRulesFromJson(_a0, _a1) } }
unsafe extern "C" fn s2095(_a0: usize, _a1: f32, _a2: i32) { hit(2095); unsafe { crate::impls::IPhysicsWorld_StepSimulation(_a0, _a1, _a2) } }
unsafe extern "C" fn s2096(_a0: usize, _a1: usize) { hit(2096); unsafe { crate::impls::IPhysicsWorld_ProcessIntersections(_a0, _a1) } }
unsafe extern "C" fn s2097(_a0: usize, _a1: usize) { hit(2097);  }
unsafe extern "C" fn s2098(_a0: usize, _a1: usize, _a2: usize, _a3: u64, _a4: i64) -> i32 { hit(2098); crate::handles::create(2098, "PhysAggregate", &[_a0, _a1, _a2]) }
unsafe extern "C" fn s2099(_a0: usize, _a1: usize, _a2: usize, _a3: u64, _a4: i64) -> i32 { hit(2099); crate::handles::create(2099, "PhysAggregate", &[_a0, _a1, _a2]) }
unsafe extern "C" fn s2100(_a0: usize, _a1: usize) { hit(2100);  }
unsafe extern "C" fn s2101(_a0: usize) -> i32 { hit(2101); unsafe { crate::impls::IPhysicsWorld_ManagedObject(_a0) } }
unsafe extern "C" fn s2102(_a0: usize, _a1: usize, _a2: usize, _a3: f32, _a4: u16) { hit(2102); unsafe { crate::impls::IPhysicsWorld_Query(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2103(_a0: usize, _a1: usize, _a2: usize, _a3: u16) { hit(2103); unsafe { crate::impls::IPhysicsWorld_Query_1(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s2104(_a0: usize, _a1: usize, _a2: usize, _a3: i32, _a4: u16) { hit(2104); unsafe { crate::impls::IPhysicsWorld_Query_2(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2105(_a0: i32, _a1: i32, _a2: i32, _a3: i64, _a4: i32) -> i32 { hit(2105); unsafe { crate::impls::ImageLoader_GetMemRequired(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2106(_a0: i32, _a1: i32, _a2: i32, _a3: i32, _a4: i64) -> i32 { hit(2106); unsafe { crate::impls::ImageLoader_GetMemRequired_1(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2107(_a0: usize, _a1: i64, _a2: usize, _a3: i64, _a4: i32, _a5: i32, _a6: i32, _a7: i32) -> i32 { hit(2107); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2108(_a0: usize) { hit(2108); unsafe { crate::impls::KeyValues3_DeleteThis(_a0) } }
unsafe extern "C" fn s2109() -> usize { hit(2109); unsafe { crate::impls::KeyValues3_Create() } }
unsafe extern "C" fn s2110(_a0: usize, _a1: usize) { hit(2110); unsafe { crate::impls::KeyValues3_CopyFrom(_a0, _a1) } }
unsafe extern "C" fn s2111(_a0: usize) -> i32 { hit(2111); unsafe { crate::impls::KeyValues3_IsArray(_a0) } }
unsafe extern "C" fn s2112(_a0: usize) -> i32 { hit(2112); unsafe { crate::impls::KeyValues3_IsTable(_a0) } }
unsafe extern "C" fn s2113(_a0: usize) -> i64 { hit(2113); unsafe { crate::impls::KeyValues3_GetType(_a0) } }
unsafe extern "C" fn s2114(_a0: usize) -> i32 { hit(2114); unsafe { crate::impls::KeyValues3_GetValueBool(_a0) } }
unsafe extern "C" fn s2115(_a0: usize) -> i32 { hit(2115); unsafe { crate::impls::KeyValues3_GetValueInt(_a0) } }
unsafe extern "C" fn s2116(_a0: usize) -> i64 { hit(2116); unsafe { crate::impls::KeyValues3_GetValueInt64(_a0) } }
unsafe extern "C" fn s2117(_a0: usize) -> u64 { hit(2117); unsafe { crate::impls::KeyValues3_GetValueUint64(_a0) } }
unsafe extern "C" fn s2118(_a0: usize) -> f32 { hit(2118); unsafe { crate::impls::KeyValues3_GetValueFloat(_a0) } }
unsafe extern "C" fn s2119(_a0: usize) -> f64 { hit(2119); unsafe { crate::impls::KeyValues3_GetValueDouble(_a0) } }
unsafe extern "C" fn s2120(_a0: usize) -> S_Sandbox_InteropData { hit(2120); crate::trace::text(unsafe { crate::impls::KeyValues3_GetValueString(_a0) }) }
unsafe extern "C" fn s2121(_a0: usize) -> S_Vector3 { hit(2121); unsafe { crate::impls::KeyValues3_GetValueVector(_a0) } }
unsafe extern "C" fn s2122(_a0: usize) -> S_Color32 { hit(2122); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2123(_a0: usize, _a1: i32) { hit(2123); unsafe { crate::impls::KeyValues3_SetValueBool(_a0, _a1) } }
unsafe extern "C" fn s2124(_a0: usize, _a1: usize) { hit(2124); unsafe { crate::impls::KeyValues3_SetValueString(_a0, _a1) } }
unsafe extern "C" fn s2125(_a0: usize, _a1: usize) { hit(2125); unsafe { crate::impls::KeyValues3_SetValueResourceString(_a0, _a1) } }
unsafe extern "C" fn s2126(_a0: usize, _a1: i32) { hit(2126); unsafe { crate::impls::KeyValues3_SetValueInt(_a0, _a1) } }
unsafe extern "C" fn s2127(_a0: usize, _a1: f32) { hit(2127); unsafe { crate::impls::KeyValues3_SetValueFloat(_a0, _a1) } }
unsafe extern "C" fn s2128(_a0: usize, _a1: i64) { hit(2128); unsafe { crate::impls::KeyValues3_SetValueInt64(_a0, _a1) } }
unsafe extern "C" fn s2129(_a0: usize, _a1: u64) { hit(2129); unsafe { crate::impls::KeyValues3_SetValueUint64(_a0, _a1) } }
unsafe extern "C" fn s2130(_a0: usize, _a1: f64) { hit(2130); unsafe { crate::impls::KeyValues3_SetValueDouble(_a0, _a1) } }
unsafe extern "C" fn s2131(_a0: usize, _a1: usize, _a2: i32) { hit(2131);  }
unsafe extern "C" fn s2132(_a0: usize, _a1: usize, _a2: usize) { hit(2132); unsafe { crate::impls::KeyValues3_SetMemberString(_a0, _a1, _a2) } }
unsafe extern "C" fn s2133(_a0: usize, _a1: usize, _a2: i32) { hit(2133); unsafe { crate::impls::KeyValues3_SetMemberInt(_a0, _a1, _a2) } }
unsafe extern "C" fn s2134(_a0: usize, _a1: usize, _a2: f32) { hit(2134); unsafe { crate::impls::KeyValues3_SetMemberFloat(_a0, _a1, _a2) } }
unsafe extern "C" fn s2135(_a0: usize, _a1: usize) -> S_Sandbox_InteropData { hit(2135); crate::trace::text(unsafe { crate::impls::KeyValues3_GetMemberString(_a0, _a1) }) }
unsafe extern "C" fn s2136(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(2136); unsafe { crate::impls::KeyValues3_GetMemberInt(_a0, _a1, _a2) } }
unsafe extern "C" fn s2137(_a0: usize, _a1: usize, _a2: f32) -> f32 { hit(2137); unsafe { crate::impls::KeyValues3_GetMemberFloat(_a0, _a1, _a2) } }
unsafe extern "C" fn s2138(_a0: usize, _a1: usize, _a2: usize) -> S_Vector3 { hit(2138); unsafe { crate::impls::KeyValues3_GetMemberVector(_a0, _a1, _a2) } }
unsafe extern "C" fn s2139(_a0: usize) { hit(2139); unsafe { crate::impls::KeyValues3_SetToEmptyArray(_a0) } }
unsafe extern "C" fn s2140(_a0: usize) -> i32 { hit(2140); unsafe { crate::impls::KeyValues3_GetArrayLength(_a0) } }
unsafe extern "C" fn s2141(_a0: usize) -> usize { hit(2141); unsafe { crate::impls::KeyValues3_ArrayAddToTail(_a0) } }
unsafe extern "C" fn s2142(_a0: usize, _a1: i32) -> usize { hit(2142); unsafe { crate::impls::KeyValues3_GetArrayElement(_a0, _a1) } }
unsafe extern "C" fn s2143(_a0: usize, _a1: i32, _a2: i32) { hit(2143); unsafe { crate::impls::KeyValues3_ArrayRemoveMultiple(_a0, _a1, _a2) } }
unsafe extern "C" fn s2144(_a0: usize, _a1: usize) -> usize { hit(2144); unsafe { crate::impls::KeyValues3_FindMember(_a0, _a1) } }
unsafe extern "C" fn s2145(_a0: usize, _a1: usize) -> usize { hit(2145); unsafe { crate::impls::KeyValues3_FindOrCreateMember(_a0, _a1) } }
unsafe extern "C" fn s2146(_a0: usize) { hit(2146); unsafe { crate::impls::KeyValues3_SetToEmptyTable(_a0) } }
unsafe extern "C" fn s2147(_a0: usize) -> i32 { hit(2147); unsafe { crate::impls::KeyValues3_GetMemberCount(_a0) } }
unsafe extern "C" fn s2148(_a0: usize, _a1: i32) -> usize { hit(2148); unsafe { crate::impls::KeyValues3_GetMember(_a0, _a1) } }
unsafe extern "C" fn s2149(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(2149); crate::trace::text(unsafe { crate::impls::KeyValues3_GetMemberName(_a0, _a1) }) }
unsafe extern "C" fn s2150(_a0: usize) -> i32 { hit(2150); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2151(_a0: usize, _a1: usize, _a2: i32) { hit(2151);  }
unsafe extern "C" fn s2152(_a0: usize) -> S_Sandbox_InteropData { hit(2152); unsafe { crate::impls::KeyValues3_Save(_a0) } }
unsafe extern "C" fn s2153(_a0: usize, _a1: usize) -> i32 { hit(2153); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2154(_a0: i32) -> i32 { hit(2154); unsafe { crate::impls::LZ4Glue_CompressBound(_a0) } }
unsafe extern "C" fn s2155(_a0: usize, _a1: usize, _a2: i32, _a3: i32) -> i32 { hit(2155); unsafe { crate::impls::LZ4Glue_Compress(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s2156(_a0: usize, _a1: usize, _a2: i32, _a3: i32, _a4: i32) -> i32 { hit(2156); unsafe { crate::impls::LZ4Glue_CompressHC(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2157(_a0: usize, _a1: usize, _a2: i32, _a3: i32) -> i32 { hit(2157); unsafe { crate::impls::LZ4Glue_Decompress(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s2158(_a0: i32) -> i32 { hit(2158); unsafe { crate::impls::LZ4Glue_CompressFrameBound(_a0) } }
unsafe extern "C" fn s2159(_a0: usize, _a1: usize, _a2: i32, _a3: i32, _a4: i32) -> i32 { hit(2159); unsafe { crate::impls::LZ4Glue_CompressFrame(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2160(_a0: usize, _a1: i32) -> i64 { hit(2160); unsafe { crate::impls::LZ4Glue_GetFrameContentSize(_a0, _a1) } }
unsafe extern "C" fn s2161(_a0: usize, _a1: usize, _a2: i32, _a3: i32) -> i32 { hit(2161); unsafe { crate::impls::LZ4Glue_DecompressFrame(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s2162(_a0: usize, _a1: i32, _a2: usize) -> usize { hit(2162); unsafe { crate::impls::MeshGlue_CreateRenderMesh(_a0, _a1, _a2) } }
unsafe extern "C" fn s2163(_a0: usize) -> i32 { hit(2163); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2164(_a0: usize, _a1: usize, _a2: u32) { hit(2164);  }
unsafe extern "C" fn s2165(_a0: usize) -> i32 { hit(2165); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2166(_a0: usize, _a1: usize, _a2: u32) { hit(2166);  }
unsafe extern "C" fn s2167(_a0: usize, _a1: i32, _a2: i32) -> i32 { hit(2167); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2168(_a0: usize, _a1: i32, _a2: i32) -> i32 { hit(2168); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2169(_a0: usize, _a1: i32, _a2: i32) -> i32 { hit(2169); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2170(_a0: usize, _a1: i32, _a2: i32, _a3: usize, _a4: u32, _a5: usize, _a6: u32, _a7: usize) -> i32 { hit(2170); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2171(_a0: usize, _a1: i32) -> i32 { hit(2171); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2172(_a0: usize, _a1: i32) -> i32 { hit(2172); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2173(_a0: usize, _a1: i32) -> i32 { hit(2173); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2174(_a0: usize, _a1: i32) -> i32 { hit(2174); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2175(_a0: usize, _a1: usize) { hit(2175); unsafe { crate::impls::MeshGlue_SetMeshMaterial(_a0, _a1) } }
unsafe extern "C" fn s2176(_a0: usize, _a1: i32) { hit(2176); unsafe { crate::impls::MeshGlue_SetMeshPrimType(_a0, _a1) } }
unsafe extern "C" fn s2177(_a0: usize, _a1: usize, _a2: usize) { hit(2177); unsafe { crate::impls::MeshGlue_SetMeshBounds(_a0, _a1, _a2) } }
unsafe extern "C" fn s2178(_a0: usize, _a1: f32) { hit(2178); unsafe { crate::impls::MeshGlue_SetMeshUvDensity(_a0, _a1) } }
unsafe extern "C" fn s2179(_a0: usize, _a1: i32, _a2: i32) { hit(2179); unsafe { crate::impls::MeshGlue_SetMeshVertexRange(_a0, _a1, _a2) } }
unsafe extern "C" fn s2180(_a0: usize, _a1: i32, _a2: i32) { hit(2180); unsafe { crate::impls::MeshGlue_SetMeshIndexRange(_a0, _a1, _a2) } }
unsafe extern "C" fn s2181(_a0: usize, _a1: usize, _a2: i32, _a3: i32, _a4: i32, _a5: i32, _a6: i32) -> i32 { hit(2181); unsafe { crate::impls::MeshGlue_AddMeshDrawCall(_a0, _a1, _a2, _a3, _a4, _a5, _a6) } }
unsafe extern "C" fn s2182(_a0: usize) { hit(2182);  }
unsafe extern "C" fn s2183(_a0: usize) { hit(2183);  }
unsafe extern "C" fn s2184(_a0: usize, _a1: i32, _a2: usize, _a3: i32) -> i32 { hit(2184); unsafe { crate::impls::MeshGlue_TriangulatePolygon(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s2185(_a0: usize, _a1: i32, _a2: usize, _a3: usize, _a4: usize) { hit(2185);  }
unsafe extern "C" fn s2186(_a0: i32, _a1: usize, _a2: i32, _a3: usize, _a4: usize, _a5: i64, _a6: i64, _a7: i32, _a8: i32, _a9: usize) { hit(2186);  }
unsafe extern "C" fn s2187(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(2187); crate::trace::text(0) }
unsafe extern "C" fn s2188(_a0: usize, _a1: i32) -> S_Sandbox_InteropData { hit(2188); unsafe { crate::impls::MeshGlue_SerializeMeshData(_a0, _a1) } }
unsafe extern "C" fn s2189(_a0: usize) -> S_Sandbox_InteropData { hit(2189); unsafe { crate::impls::MeshGlue_SerializeModelData(_a0) } }
unsafe extern "C" fn s2190(_a0: usize) -> S_Sandbox_InteropData { hit(2190); crate::trace::text(0) }
unsafe extern "C" fn s2191(_a0: usize) -> S_Sandbox_InteropData { hit(2191); crate::trace::text(0) }
unsafe extern "C" fn s2192(_a0: usize) -> S_Sandbox_InteropData { hit(2192); crate::trace::text(0) }
unsafe extern "C" fn s2193(_a0: usize) -> usize { hit(2193); crate::trace::object(2193) }
unsafe extern "C" fn s2194(_a0: usize, _a1: i32, _a2: usize, _a3: i32, _a4: usize) { hit(2194);  }
unsafe extern "C" fn s2195(_a0: usize, _a1: usize, _a2: i64) { hit(2195); unsafe { crate::impls::NativeLowLevel_Copy(_a0, _a1, _a2) } }
unsafe extern "C" fn s2196(_a0: usize, _a1: i32, _a2: u32) -> u64 { hit(2196); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2197(_a0: i32, _a1: i32) -> usize { hit(2197); unsafe { crate::impls::OpusDecoder_Open(_a0, _a1) } }
unsafe extern "C" fn s2198(_a0: usize, _a1: usize, _a2: i32, _a3: usize, _a4: i32) -> i32 { hit(2198); unsafe { crate::impls::OpusDecoder_Decode(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2199(_a0: usize) { hit(2199); unsafe { crate::impls::OpusDecoder_Close(_a0) } }
unsafe extern "C" fn s2200(_a0: usize) -> S_PhysicsTrace_Result { hit(2200); unsafe { crate::impls::PhysicsTrace_Trace(_a0) } }
unsafe extern "C" fn s2201(_a0: usize, _a1: usize) { hit(2201); unsafe { crate::impls::PhysicsTrace_TraceAll(_a0, _a1) } }
unsafe extern "C" fn s2202(_a0: usize, _a1: usize, _a2: usize) -> S_PhysicsTrace_Result { hit(2202); unsafe { crate::impls::PhysicsTrace_TraceAgainstCapsule(_a0, _a1, _a2) } }
unsafe extern "C" fn s2203(_a0: usize, _a1: usize, _a2: usize) -> S_PhysicsTrace_Result { hit(2203); unsafe { crate::impls::PhysicsTrace_TraceAgainstBBox(_a0, _a1, _a2) } }
unsafe extern "C" fn s2204(_a0: usize, _a1: usize, _a2: usize) -> S_PhysicsTrace_Result { hit(2204); unsafe { crate::impls::PhysicsTrace_TraceAgainstSphere(_a0, _a1, _a2) } }
unsafe extern "C" fn s2205(_a0: usize, _a1: usize, _a2: i32) -> u32 { hit(2205); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2206(_a0: u32) -> S_Sandbox_InteropData { hit(2206); crate::trace::text(0) }
unsafe extern "C" fn s2207(_a0: u32) -> S_Sandbox_InteropData { hit(2207); crate::trace::text(0) }
unsafe extern "C" fn s2208(_a0: u32) -> i32 { hit(2208); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2209(_a0: usize) -> u32 { hit(2209); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2210(_a0: u32) -> S_Sandbox_InteropData { hit(2210); crate::trace::text(0) }
unsafe extern "C" fn s2211() -> i32 { hit(2211); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2212() -> i32 { hit(2212); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2213(_a0: u32, _a1: u32) -> u64 { hit(2213); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2214(_a0: u64) { hit(2214);  }
unsafe extern "C" fn s2215() -> u32 { hit(2215); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2216() { hit(2216);  }
unsafe extern "C" fn s2217() -> u64 { hit(2217); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2218() -> u64 { hit(2218); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2219() -> u64 { hit(2219); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2220() -> u64 { hit(2220); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2221() -> i32 { hit(2221); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2222(_a0: i32, _a1: usize, _a2: i32, _a3: usize) -> i32 { hit(2222); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2223(_a0: usize, _a1: usize) { hit(2223);  }
unsafe extern "C" fn s2224(_a0: i32) -> f32 { hit(2224); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2225(_a0: usize, _a1: i32) -> i32 { hit(2225); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2226(_a0: usize, _a1: i32, _a2: i32) -> u32 { hit(2226); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2227(_a0: usize, _a1: i32, _a2: i32) -> i32 { hit(2227); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2228(_a0: usize, _a1: i32, _a2: i32) -> i32 { hit(2228); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2229(_a0: usize, _a1: i32) -> usize { hit(2229); unsafe { crate::impls::RsrcRdrGl_LoadKV3(_a0, _a1) } }
unsafe extern "C" fn s2230(_a0: usize, _a1: i32, _a2: i32) -> i32 { hit(2230); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2231(_a0: usize, _a1: i32, _a2: i32) -> f32 { hit(2231); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2232(_a0: usize, _a1: i32, _a2: usize, _a3: i32) -> i32 { hit(2232); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2233(_a0: usize, _a1: i32, _a2: i32) -> i32 { hit(2233); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2234(_a0: usize, _a1: i32, _a2: i32, _a3: usize, _a4: i32) -> i32 { hit(2234); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2235(_a0: usize, _a1: usize, _a2: usize) { hit(2235);  }
unsafe extern "C" fn s2236(_a0: usize) -> S_Capsule { hit(2236); unsafe { crate::impls::Get__RnCapsuleDesc_t_m_Capsule(_a0) } }
unsafe extern "C" fn s2237(_a0: usize, _a1: usize) { hit(2237); unsafe { crate::state::set_from::<S_Capsule>(_a0, 91, _a1) } }
unsafe extern "C" fn s2238(_a0: usize) -> u32 { hit(2238); crate::state::get::<u32>(_a0, 92) }
unsafe extern "C" fn s2239(_a0: usize, _a1: u32) { hit(2239); crate::state::set(_a0, 92, _a1) }
unsafe extern "C" fn s2240(_a0: usize) -> u32 { hit(2240); crate::state::get::<u32>(_a0, 93) }
unsafe extern "C" fn s2241(_a0: usize, _a1: u32) { hit(2241); crate::state::set(_a0, 93, _a1) }
unsafe extern "C" fn s2242(_a0: usize) -> usize { hit(2242); unsafe { crate::impls::RnHullDesc_t_GetHull(_a0) } }
unsafe extern "C" fn s2243(_a0: usize) -> u32 { hit(2243); crate::state::get::<u32>(_a0, 94) }
unsafe extern "C" fn s2244(_a0: usize, _a1: u32) { hit(2244); crate::state::set(_a0, 94, _a1) }
unsafe extern "C" fn s2245(_a0: usize) -> u32 { hit(2245); crate::state::get::<u32>(_a0, 95) }
unsafe extern "C" fn s2246(_a0: usize, _a1: u32) { hit(2246); crate::state::set(_a0, 95, _a1) }
unsafe extern "C" fn s2247(_a0: usize) -> i32 { hit(2247); unsafe { crate::impls::RnHull_t_GetVertexCount(_a0) } }
unsafe extern "C" fn s2248(_a0: usize) -> i32 { hit(2248); unsafe { crate::impls::RnHull_t_GetEdgeCount(_a0) } }
unsafe extern "C" fn s2249(_a0: usize) -> f32 { hit(2249); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2250(_a0: usize) -> S_Vector3 { hit(2250); unsafe { crate::impls::RnHull_t_GetMassCenter(_a0) } }
unsafe extern "C" fn s2251(_a0: usize) -> S_Vector3 { hit(2251); unsafe { crate::impls::RnHull_t_GetCentroid(_a0) } }
unsafe extern "C" fn s2252(_a0: usize) -> f32 { hit(2252); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2253(_a0: usize) -> i32 { hit(2253); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2254(_a0: usize) -> S_BBox { hit(2254); unsafe { crate::impls::RnHull_t_GetBbox(_a0) } }
unsafe extern "C" fn s2255(_a0: usize, _a1: i32) -> S_Vector3 { hit(2255); unsafe { crate::impls::RnHull_t_GetVertex(_a0, _a1) } }
unsafe extern "C" fn s2256(_a0: usize, _a1: i32, _a2: usize, _a3: usize) { hit(2256); unsafe { crate::impls::RnHull_t_GetEdgeVertex(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s2257(_a0: usize) -> usize { hit(2257); unsafe { crate::impls::RnMeshDesc_t_GetMesh(_a0) } }
unsafe extern "C" fn s2258(_a0: usize) -> u32 { hit(2258); crate::state::get::<u32>(_a0, 96) }
unsafe extern "C" fn s2259(_a0: usize, _a1: u32) { hit(2259); crate::state::set(_a0, 96, _a1) }
unsafe extern "C" fn s2260(_a0: usize) -> u32 { hit(2260); crate::state::get::<u32>(_a0, 97) }
unsafe extern "C" fn s2261(_a0: usize, _a1: u32) { hit(2261); crate::state::set(_a0, 97, _a1) }
unsafe extern "C" fn s2262(_a0: usize) -> i32 { hit(2262); unsafe { crate::impls::RnMesh_t_GetTriangleCount(_a0) } }
unsafe extern "C" fn s2263(_a0: usize) -> i32 { hit(2263); unsafe { crate::impls::RnMesh_t_GetVertexCount(_a0) } }
unsafe extern "C" fn s2264(_a0: usize, _a1: i32) -> S_Vector3 { hit(2264); unsafe { crate::impls::RnMesh_t_GetVertex(_a0, _a1) } }
unsafe extern "C" fn s2265(_a0: usize) -> i32 { hit(2265); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2266(_a0: usize) -> i32 { hit(2266); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2267(_a0: usize) -> S_BBox { hit(2267); unsafe { crate::impls::RnMesh_t_GetBbox(_a0) } }
unsafe extern "C" fn s2268(_a0: usize) -> i32 { hit(2268); unsafe { crate::impls::RnMesh_t_GetMaterialCount(_a0) } }
unsafe extern "C" fn s2269(_a0: usize, _a1: i32) -> i32 { hit(2269); unsafe { crate::impls::RnMesh_t_GetTriangleMaterial(_a0, _a1) } }
unsafe extern "C" fn s2270(_a0: usize, _a1: i32, _a2: usize, _a3: usize, _a4: usize) { hit(2270); unsafe { crate::impls::RnMesh_t_GetTriangleIndices(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2271(_a0: usize, _a1: i32, _a2: usize, _a3: usize, _a4: usize) { hit(2271); unsafe { crate::impls::RnMesh_t_GetTriangle(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2272(_a0: usize, _a1: usize, _a2: usize) { hit(2272);  }
unsafe extern "C" fn s2273(_a0: usize) -> S_Sandbox_Sphere { hit(2273); unsafe { crate::impls::Get__RnSphereDesc_t_m_Sphere(_a0) } }
unsafe extern "C" fn s2274(_a0: usize, _a1: usize) { hit(2274); unsafe { crate::state::set_from::<S_Sandbox_Sphere>(_a0, 98, _a1) } }
unsafe extern "C" fn s2275(_a0: usize) -> u32 { hit(2275); crate::state::get::<u32>(_a0, 99) }
unsafe extern "C" fn s2276(_a0: usize, _a1: u32) { hit(2276); crate::state::set(_a0, 99, _a1) }
unsafe extern "C" fn s2277(_a0: usize) -> u32 { hit(2277); crate::state::get::<u32>(_a0, 100) }
unsafe extern "C" fn s2278(_a0: usize, _a1: u32) { hit(2278); crate::state::set(_a0, 100, _a1) }
unsafe extern "C" fn s2279(_a0: i32) -> i32 { hit(2279); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2280(_a0: i32) -> i32 { hit(2280); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2281(_a0: i32) -> i32 { hit(2281); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2282() -> S_Sandbox_InteropData { hit(2282); crate::trace::text(0) }
unsafe extern "C" fn s2283(_a0: i32) -> S_Sandbox_InteropData { hit(2283); crate::trace::text(0) }
unsafe extern "C" fn s2284() -> i32 { hit(2284); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2285() { hit(2285);  }
unsafe extern "C" fn s2286(_a0: u64, _a1: usize) -> S_Sandbox_InteropData { hit(2286); unsafe { crate::impls::Steam_Auth_GetTicket(_a0, _a1) } }
unsafe extern "C" fn s2287(_a0: u64, _a1: usize, _a2: i32) -> i64 { hit(2287); unsafe { crate::impls::Steam_Auth_BeginSession(_a0, _a1, _a2) } }
unsafe extern "C" fn s2288(_a0: u64) { hit(2288); unsafe { crate::impls::Steam_Auth_EndSession(_a0) } }
unsafe extern "C" fn s2289(_a0: u32) { hit(2289);  }
unsafe extern "C" fn s2290() -> i32 { hit(2290); unsafe { crate::impls::Steam_Friends_IsAvailable() } }
unsafe extern "C" fn s2291(_a0: u64) -> S_Sandbox_InteropData { hit(2291); crate::trace::text(0) }
unsafe extern "C" fn s2292(_a0: u64) -> u64 { hit(2292); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2293() -> S_Sandbox_InteropData { hit(2293); crate::trace::text(0) }
unsafe extern "C" fn s2294() -> S_Sandbox_InteropData { hit(2294); crate::trace::text(0) }
unsafe extern "C" fn s2295(_a0: u64) -> i64 { hit(2295); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2296(_a0: u64) -> i64 { hit(2296); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2297(_a0: u64) -> S_Sandbox_InteropData { hit(2297); crate::trace::text(0) }
unsafe extern "C" fn s2298(_a0: u64) -> S_Sandbox_InteropData { hit(2298); crate::trace::text(0) }
unsafe extern "C" fn s2299(_a0: u64, _a1: usize) -> i32 { hit(2299); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2300(_a0: u64, _a1: i32) -> i32 { hit(2300); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2301(_a0: u64, _a1: i64) -> i32 { hit(2301); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2302(_a0: usize, _a1: u64) { hit(2302);  }
unsafe extern "C" fn s2303(_a0: usize) { hit(2303);  }
unsafe extern "C" fn s2304(_a0: u64) { hit(2304);  }
unsafe extern "C" fn s2305(_a0: u64, _a1: usize) -> i32 { hit(2305); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2306(_a0: u64, _a1: usize) -> S_Sandbox_InteropData { hit(2306); crate::trace::text(0) }
unsafe extern "C" fn s2307(_a0: usize, _a1: usize) -> i32 { hit(2307); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2308() { hit(2308);  }
unsafe extern "C" fn s2309() -> i32 { hit(2309); unsafe { crate::impls::Steam_GameServer_IsAvailable() } }
unsafe extern "C" fn s2310(_a0: usize) { hit(2310); unsafe { crate::impls::Steam_GameServer_SetServerName(_a0) } }
unsafe extern "C" fn s2311(_a0: usize) { hit(2311); unsafe { crate::impls::Steam_GameServer_SetMapName(_a0) } }
unsafe extern "C" fn s2312(_a0: usize) { hit(2312); unsafe { crate::impls::Steam_GameServer_SetGameTags(_a0) } }
unsafe extern "C" fn s2313(_a0: usize, _a1: usize) { hit(2313);  }
unsafe extern "C" fn s2314(_a0: i32) { hit(2314);  }
unsafe extern "C" fn s2315(_a0: usize, _a1: usize, _a2: usize, _a3: i32, _a4: i32, _a5: usize) { hit(2315); unsafe { crate::impls::Steam_GameServer_SetAdvertisement(_a0, _a1, _a2, _a3, _a4, _a5) } }
unsafe extern "C" fn s2316(_a0: i32) { hit(2316); unsafe { crate::impls::Steam_GameServer_SetPasswordProtected(_a0) } }
unsafe extern "C" fn s2317(_a0: usize) { hit(2317); unsafe { crate::impls::Steam_GameServer_LogOn(_a0) } }
unsafe extern "C" fn s2318() { hit(2318); unsafe { crate::impls::Steam_GameServer_LogOff() } }
unsafe extern "C" fn s2319(_a0: usize) { hit(2319);  }
unsafe extern "C" fn s2320() -> i32 { hit(2320); unsafe { crate::impls::Steam_GameServer_IsLoggedOn() } }
unsafe extern "C" fn s2321() -> S_Sandbox_InteropData { hit(2321); crate::trace::text(0) }
unsafe extern "C" fn s2322(_a0: i32, _a1: i32, _a2: usize) { hit(2322); unsafe { crate::impls::Steam_GameServer_Initialize(_a0, _a1, _a2) } }
unsafe extern "C" fn s2323() -> u64 { hit(2323); unsafe { crate::impls::Steam_GameServer_GetSteamId() } }
unsafe extern "C" fn s2324() { hit(2324); unsafe { crate::impls::Steam_GameServer_Shutdown() } }
unsafe extern "C" fn s2325(_a0: u64) -> u32 { hit(2325); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2326() -> i32 { hit(2326); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2327() { hit(2327);  }
unsafe extern "C" fn s2328(_a0: usize) -> u64 { hit(2328); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2329(_a0: u32) { hit(2329);  }
unsafe extern "C" fn s2330(_a0: u32, _a1: usize) { hit(2330);  }
unsafe extern "C" fn s2331(_a0: u32, _a1: usize) { hit(2331);  }
unsafe extern "C" fn s2332(_a0: u32, _a1: u32, _a2: u32) { hit(2332);  }
unsafe extern "C" fn s2333(_a0: u32, _a1: i32) { hit(2333);  }
unsafe extern "C" fn s2334(_a0: u32, _a1: i32) { hit(2334);  }
unsafe extern "C" fn s2335(_a0: u32, _a1: f32) { hit(2335);  }
unsafe extern "C" fn s2336(_a0: u32, _a1: u32, _a2: i64, _a3: i32) { hit(2336);  }
unsafe extern "C" fn s2337(_a0: u32, _a1: u32, _a2: i64) { hit(2337);  }
unsafe extern "C" fn s2338(_a0: u32, _a1: i64, _a2: i32) { hit(2338);  }
unsafe extern "C" fn s2339(_a0: u32, _a1: i32, _a2: i32) { hit(2339);  }
unsafe extern "C" fn s2340(_a0: u32, _a1: i32) { hit(2340);  }
unsafe extern "C" fn s2341() -> usize { hit(2341); crate::trace::object(2341) }
unsafe extern "C" fn s2342(_a0: i32) -> S_Sandbox_InteropData { hit(2342); crate::trace::text(0) }
unsafe extern "C" fn s2343(_a0: usize, _a1: i32) -> u64 { hit(2343); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2344(_a0: u64) -> i32 { hit(2344); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2345(_a0: S_Sandbox_InteropData) -> usize { hit(2345); crate::trace::object(2345) }
unsafe extern "C" fn s2346(_a0: usize) { hit(2346);  }
unsafe extern "C" fn s2347(_a0: usize) -> i32 { hit(2347); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2348(_a0: usize) -> i32 { hit(2348); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2349(_a0: usize) -> S_Sandbox_InteropData { hit(2349); crate::trace::text(0) }
unsafe extern "C" fn s2350(_a0: usize) -> S_Sandbox_InteropData { hit(2350); crate::trace::text(0) }
unsafe extern "C" fn s2351(_a0: u64) -> u64 { hit(2351); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2352(_a0: u64, _a1: usize, _a2: usize) -> i32 { hit(2352); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2353(_a0: u64) -> S_Sandbox_InteropData { hit(2353); crate::trace::text(0) }
unsafe extern "C" fn s2354() -> i32 { hit(2354); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2355(_a0: i32, _a1: i32, _a2: usize) -> u64 { hit(2355); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2356(_a0: i64, _a1: i32) -> u64 { hit(2356); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2357(_a0: u64) -> u64 { hit(2357); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2358(_a0: u64) { hit(2358);  }
unsafe extern "C" fn s2359(_a0: u64, _a1: u64) -> i32 { hit(2359); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2360(_a0: u64) -> i32 { hit(2360); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2361(_a0: u64) -> S_Sandbox_InteropData { hit(2361); crate::trace::text(0) }
unsafe extern "C" fn s2362(_a0: u64, _a1: usize) -> S_Sandbox_InteropData { hit(2362); crate::trace::text(0) }
unsafe extern "C" fn s2363(_a0: u64, _a1: usize, _a2: usize) -> i32 { hit(2363); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2364(_a0: u64) -> S_Sandbox_InteropData { hit(2364); crate::trace::text(0) }
unsafe extern "C" fn s2365(_a0: u64, _a1: usize) -> i32 { hit(2365); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2366(_a0: u64) -> i32 { hit(2366); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2367(_a0: u64, _a1: u64, _a2: usize) -> S_Sandbox_InteropData { hit(2367); crate::trace::text(0) }
unsafe extern "C" fn s2368(_a0: u64, _a1: usize, _a2: usize) { hit(2368);  }
unsafe extern "C" fn s2369(_a0: u64, _a1: usize, _a2: i32) -> i32 { hit(2369); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2370(_a0: u64, _a1: i32) -> i32 { hit(2370); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2371(_a0: u64) -> i32 { hit(2371); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2372(_a0: u64, _a1: i64) -> i32 { hit(2372); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2373(_a0: u64) -> u64 { hit(2373); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2374(_a0: u64, _a1: u64) -> i32 { hit(2374); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2375(_a0: u32) -> usize { hit(2375); unsafe { crate::impls::StmMtchmkng_ServerList_Create(_a0) } }
unsafe extern "C" fn s2376(_a0: usize) { hit(2376); unsafe { crate::impls::StmMtchmkng_ServerList_Destroy(_a0) } }
unsafe extern "C" fn s2377(_a0: usize, _a1: i32) { hit(2377); unsafe { crate::impls::StmMtchmkng_ServerList_StartQuery(_a0, _a1) } }
unsafe extern "C" fn s2378(_a0: usize, _a1: usize, _a2: usize) { hit(2378); unsafe { crate::impls::StmMtchmkng_ServerList_AddFilter(_a0, _a1, _a2) } }
unsafe extern "C" fn s2379() { hit(2379);  }
unsafe extern "C" fn s2380(_a0: u32, _a1: i32, _a2: u64) { hit(2380); unsafe { crate::impls::StmMtchmkng_ServerList_RequestRules(_a0, _a1, _a2) } }
unsafe extern "C" fn s2381(_a0: u32, _a1: i32, _a2: u64) -> i32 { hit(2381); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2382(_a0: u64) { hit(2382);  }
unsafe extern "C" fn s2383() -> i32 { hit(2383); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2384(_a0: u64, _a1: usize, _a2: usize) -> i64 { hit(2384); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2385(_a0: u64, _a1: usize, _a2: i32, _a3: i64, _a4: i32) -> i64 { hit(2385); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2386(_a0: i32, _a1: usize, _a2: i32) -> i32 { hit(2386); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2387(_a0: u64) -> i32 { hit(2387); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2388(_a0: u64, _a1: i32) -> i32 { hit(2388); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2389(_a0: u64) -> i32 { hit(2389); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2390(_a0: usize, _a1: usize, _a2: usize, _a3: usize) -> usize { hit(2390); unsafe { crate::impls::StmNtwrkng_Messages_GetMessageData(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s2391(_a0: usize, _a1: i32) { hit(2391); unsafe { crate::impls::StmNtwrkng_Messages_ReleaseMessages(_a0, _a1) } }
unsafe extern "C" fn s2392(_a0: u64) -> S_Sandbox_Network_SteamConnectionStats { hit(2392); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2393(_a0: u64, _a1: usize) -> S_Sandbox_InteropData { hit(2393); crate::trace::text(0) }
unsafe extern "C" fn s2394(_a0: i32) -> S_Sandbox_Network_HSteamListenSocket { hit(2394); unsafe { crate::impls::StmNtwrkng_Sockets_CreateListenSocketP2P(_a0) } }
unsafe extern "C" fn s2395(_a0: i32) -> S_Sandbox_Network_HSteamListenSocket { hit(2395); unsafe { crate::impls::StmNtwrkng_Sockets_CreateListenSocketIP(_a0) } }
unsafe extern "C" fn s2396() -> S_Sandbox_Network_HSteamListenSocket { hit(2396); unsafe { crate::impls::StmNtwrkng_Sockets_CreateListenSocketP2PFakeIP() } }
unsafe extern "C" fn s2397() { hit(2397);  }
unsafe extern "C" fn s2398(_a0: S_Sandbox_Network_HSteamListenSocket) { hit(2398); unsafe { crate::impls::StmNtwrkng_Sockets_CloseListenSocket(_a0) } }
unsafe extern "C" fn s2399(_a0: S_Sandbox_Network_HSteamListenSocket) -> S_Sandbox_InteropData { hit(2399); crate::trace::text(unsafe { crate::impls::StmNtwrkng_Sockets_GetListenSocketAddress(_a0) }) }
unsafe extern "C" fn s2400(_a0: S_Sandbox_Network_HSteamNetConnection) -> S_Sandbox_InteropData { hit(2400); crate::trace::text(unsafe { crate::impls::StmNtwrkng_Sockets_GetRemoteAddress(_a0) }) }
unsafe extern "C" fn s2401() -> S_Sandbox_InteropData { hit(2401); crate::trace::text(unsafe { crate::impls::StmNtwrkng_Sockets_GetIdentity() }) }
unsafe extern "C" fn s2402() -> S_Sandbox_Network_HSteamNetPollGroup { hit(2402); unsafe { crate::impls::StmNtwrkng_Sockets_CreatePollGroup() } }
unsafe extern "C" fn s2403(_a0: S_Sandbox_Network_HSteamNetPollGroup) { hit(2403); unsafe { crate::impls::StmNtwrkng_Sockets_DestroyPollGroup(_a0) } }
unsafe extern "C" fn s2404(_a0: S_Sandbox_Network_HSteamNetConnection, _a1: S_Sandbox_Network_HSteamNetPollGroup) { hit(2404); unsafe { crate::impls::StmNtwrkng_Sockets_SetConnectionPollGroup(_a0, _a1) } }
unsafe extern "C" fn s2405(_a0: S_Sandbox_Network_HSteamNetPollGroup, _a1: usize, _a2: i32) -> i32 { hit(2405); unsafe { crate::impls::StmNtwrkng_Sockets_ReceiveMessagesOnPollGroup(_a0, _a1, _a2) } }
unsafe extern "C" fn s2406(_a0: u64, _a1: i32) -> S_Sandbox_Network_HSteamNetConnection { hit(2406); unsafe { crate::impls::StmNtwrkng_Sockets_ConnectP2P(_a0, _a1) } }
unsafe extern "C" fn s2407(_a0: usize) -> S_Sandbox_Network_HSteamNetConnection { hit(2407); unsafe { crate::impls::StmNtwrkng_Sockets_ConnectByIPAddress(_a0) } }
unsafe extern "C" fn s2408(_a0: S_Sandbox_Network_HSteamNetConnection, _a1: i32, _a2: usize) { hit(2408); unsafe { crate::impls::StmNtwrkng_Sockets_CloseConnection(_a0, _a1, _a2) } }
unsafe extern "C" fn s2409(_a0: S_Sandbox_Network_HSteamNetConnection, _a1: i32, _a2: usize) { hit(2409); unsafe { crate::impls::StmNtwrkng_Sockets_DropConnection(_a0, _a1, _a2) } }
unsafe extern "C" fn s2410(_a0: usize, _a1: i32, _a2: usize) { hit(2410); unsafe { crate::impls::StmNtwrkng_Sockets_SendMessages(_a0, _a1, _a2) } }
unsafe extern "C" fn s2411(_a0: S_Sandbox_Network_HSteamNetConnection, _a1: usize, _a2: i32) -> i32 { hit(2411); unsafe { crate::impls::StmNtwrkng_Sockets_ReceiveMessagesOnConnection(_a0, _a1, _a2) } }
unsafe extern "C" fn s2412() -> i32 { hit(2412); unsafe { crate::impls::StmNtwrkng_Sockets_IsAvailable() } }
unsafe extern "C" fn s2413(_a0: S_Sandbox_Network_HSteamNetConnection) -> S_Sandbox_Network_SteamConnectionStats { hit(2413); unsafe { crate::impls::StmNtwrkng_Sockets_GetConnectionStats(_a0) } }
unsafe extern "C" fn s2414(_a0: S_Sandbox_Network_HSteamNetConnection, _a1: i32, _a2: i32, _a3: i32) -> i32 { hit(2414); unsafe { crate::impls::StmNtwrkng_Sockets_UpdateSendRate(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s2415(_a0: S_Sandbox_Network_HSteamNetConnection, _a1: usize) -> S_Sandbox_InteropData { hit(2415); crate::trace::text(0) }
unsafe extern "C" fn s2416(_a0: i32, _a1: i32) -> i32 { hit(2416); unsafe { crate::impls::StmNtwrkng_Sockets_Initialize(_a0, _a1) } }
unsafe extern "C" fn s2417(_a0: i32) { hit(2417);  }
unsafe extern "C" fn s2418(_a0: usize) -> i64 { hit(2418); unsafe { crate::impls::StmNtwrkng_Utils_GetRelayNetworkStatus(_a0) } }
unsafe extern "C" fn s2419(_a0: S_Sandbox_Network_HSteamNetConnection, _a1: S_Sandbox_InteropData, _a2: i64) -> usize { hit(2419); unsafe { crate::impls::StmNtwrkng_Utils_AllocateMessage(_a0, _a1, _a2) } }
unsafe extern "C" fn s2420(_a0: i32) -> i32 { hit(2420); unsafe { crate::impls::StmNtwrkng_Utils_SetSendRate(_a0) } }
unsafe extern "C" fn s2421(_a0: i32, _a1: i32) -> i32 { hit(2421); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2422() -> S_Sandbox_InteropData { hit(2422); crate::trace::text(0) }
unsafe extern "C" fn s2423(_a0: usize) -> i32 { hit(2423); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2424(_a0: u64) -> u64 { hit(2424); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2425(_a0: u64, _a1: u64, _a2: i32) -> S_Sandbox_InteropData { hit(2425); crate::trace::text(0) }
unsafe extern "C" fn s2426() { hit(2426); unsafe { crate::impls::Steam_Runtime_RunCallbacks() } }
unsafe extern "C" fn s2427(_a0: usize, _a1: u32, _a2: i32, _a3: i32) -> i32 { hit(2427); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2428() -> i32 { hit(2428); unsafe { crate::impls::Steam_User_IsAvailable() } }
unsafe extern "C" fn s2429() -> i32 { hit(2429); unsafe { crate::impls::Steam_User_IsLoggedOn() } }
unsafe extern "C" fn s2430() -> u64 { hit(2430); unsafe { crate::impls::Steam_User_GetSteamId() } }
unsafe extern "C" fn s2431() -> i32 { hit(2431); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2432() -> i32 { hit(2432); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2433(_a0: i32, _a1: usize, _a2: usize) -> i32 { hit(2433); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2434(_a0: i32, _a1: usize, _a2: i32) -> i32 { hit(2434); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2435(_a0: u64) -> i64 { hit(2435); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2436() -> i32 { hit(2436); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2437(_a0: i64, _a1: u64, _a2: usize) -> S_Sandbox_InteropData { hit(2437); crate::trace::text(unsafe { crate::impls::Steam_Utils_FilterText(_a0, _a1, _a2) }) }
unsafe extern "C" fn s2438(_a0: u64, _a1: usize, _a2: usize) -> i32 { hit(2438); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2439(_a0: u64) { hit(2439);  }
unsafe extern "C" fn s2440() { hit(2440);  }
unsafe extern "C" fn s2441(_a0: u64) -> u64 { hit(2441); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2442(_a0: u64) -> i64 { hit(2442); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2443(_a0: u64, _a1: i32) -> u64 { hit(2443); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2444(_a0: u64) -> i64 { hit(2444); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2445(_a0: u64, _a1: i32) -> u64 { hit(2445); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2446(_a0: u64) -> i64 { hit(2446); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2447() -> S_Sandbox_InteropData { hit(2447); crate::trace::text(0) }
unsafe extern "C" fn s2448() -> S_Sandbox_InteropData { hit(2448); crate::trace::text(0) }
unsafe extern "C" fn s2449(_a0: u64) -> i32 { hit(2449); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2450(_a0: u64) -> S_Sandbox_InteropData { hit(2450); crate::trace::text(0) }
unsafe extern "C" fn s2451(_a0: u64, _a1: i32) -> i32 { hit(2451); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2452(_a0: u64) { hit(2452);  }
unsafe extern "C" fn s2453(_a0: u64) { hit(2453);  }
unsafe extern "C" fn s2454(_a0: u64) { hit(2454);  }
unsafe extern "C" fn s2455(_a0: u64) { hit(2455);  }
unsafe extern "C" fn s2456(_a0: usize) -> i32 { hit(2456); unsafe { crate::impls::Steam_Workshop_InitWorkshopForGameServer(_a0) } }
unsafe extern "C" fn s2457() -> u64 { hit(2457); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2458() -> u64 { hit(2458); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2459(_a0: u64) -> usize { hit(2459); crate::trace::object(2459) }
unsafe extern "C" fn s2460(_a0: u64) -> usize { hit(2460); crate::trace::object(2460) }
unsafe extern "C" fn s2461(_a0: usize) { hit(2461);  }
unsafe extern "C" fn s2462(_a0: usize) -> u64 { hit(2462); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2463(_a0: usize, _a1: usize, _a2: usize) -> u64 { hit(2463); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2464(_a0: usize, _a1: u64) -> i64 { hit(2464); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2465(_a0: usize, _a1: u64, _a2: i32) -> u64 { hit(2465); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2466(_a0: u64, _a1: i32) -> i64 { hit(2466); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2467(_a0: usize) -> S_Sandbox_Services_WorkshopProgress { hit(2467); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2468(_a0: usize) -> i32 { hit(2468); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2469(_a0: usize) { hit(2469);  }
unsafe extern "C" fn s2470() { hit(2470);  }
unsafe extern "C" fn s2471() -> S_Sandbox_InteropData { hit(2471); crate::trace::text(0) }
unsafe extern "C" fn s2472(_a0: usize) -> i32 { hit(2472); unsafe { crate::impls::VPhysXBodyPart_t_GetSphereCount(_a0) } }
unsafe extern "C" fn s2473(_a0: usize, _a1: i32) -> usize { hit(2473); unsafe { crate::impls::VPhysXBodyPart_t_GetSphere(_a0, _a1) } }
unsafe extern "C" fn s2474(_a0: usize) -> i32 { hit(2474); unsafe { crate::impls::VPhysXBodyPart_t_GetCapsuleCount(_a0) } }
unsafe extern "C" fn s2475(_a0: usize, _a1: i32) -> usize { hit(2475); unsafe { crate::impls::VPhysXBodyPart_t_GetCapsule(_a0, _a1) } }
unsafe extern "C" fn s2476(_a0: usize) -> i32 { hit(2476); unsafe { crate::impls::VPhysXBodyPart_t_GetHullCount(_a0) } }
unsafe extern "C" fn s2477(_a0: usize, _a1: i32) -> usize { hit(2477); unsafe { crate::impls::VPhysXBodyPart_t_GetHull(_a0, _a1) } }
unsafe extern "C" fn s2478(_a0: usize) -> i32 { hit(2478); unsafe { crate::impls::VPhysXBodyPart_t_GetMeshCount(_a0) } }
unsafe extern "C" fn s2479(_a0: usize, _a1: i32) -> usize { hit(2479); unsafe { crate::impls::VPhysXBodyPart_t_GetMesh(_a0, _a1) } }
unsafe extern "C" fn s2480(_a0: usize) -> i32 { hit(2480); unsafe { crate::impls::VPhysXBodyPart_t_GetCollisionAttributeCount(_a0) } }
unsafe extern "C" fn s2481(_a0: usize, _a1: i32) -> u16 { hit(2481); unsafe { crate::impls::VPhysXBodyPart_t_GetCollisionAttributeIndex(_a0, _a1) } }
unsafe extern "C" fn s2482(_a0: usize) -> u32 { hit(2482); unsafe { crate::impls::Get__VPhysXBodyPart_t_m_nFlags(_a0) } }
unsafe extern "C" fn s2483(_a0: usize, _a1: u32) { hit(2483); unsafe { crate::impls::Set__VPhysXBodyPart_t_m_nFlags(_a0, _a1) } }
unsafe extern "C" fn s2484(_a0: usize) -> f32 { hit(2484); unsafe { crate::impls::Get__VPhysXBodyPart_t_m_flMass(_a0) } }
unsafe extern "C" fn s2485(_a0: usize, _a1: f32) { hit(2485); unsafe { crate::impls::Set__VPhysXBodyPart_t_m_flMass(_a0, _a1) } }
unsafe extern "C" fn s2486(_a0: usize) -> u16 { hit(2486); crate::state::get::<u16>(_a0, 103) }
unsafe extern "C" fn s2487(_a0: usize, _a1: u16) { hit(2487); crate::state::set(_a0, 103, _a1) }
unsafe extern "C" fn s2488(_a0: usize) -> f32 { hit(2488); unsafe { crate::impls::Get__VPhysXBodyPart_t_m_flInertiaScale(_a0) } }
unsafe extern "C" fn s2489(_a0: usize, _a1: f32) { hit(2489); unsafe { crate::impls::Set__VPhysXBodyPart_t_m_flInertiaScale(_a0, _a1) } }
unsafe extern "C" fn s2490(_a0: usize) -> f32 { hit(2490); unsafe { crate::impls::Get__VPhysXBodyPart_t_m_flLinearDamping(_a0) } }
unsafe extern "C" fn s2491(_a0: usize, _a1: f32) { hit(2491); unsafe { crate::impls::Set__VPhysXBodyPart_t_m_flLinearDamping(_a0, _a1) } }
unsafe extern "C" fn s2492(_a0: usize) -> f32 { hit(2492); unsafe { crate::impls::Get__VPhysXBodyPart_t_m_flAngularDamping(_a0) } }
unsafe extern "C" fn s2493(_a0: usize, _a1: f32) { hit(2493); unsafe { crate::impls::Set__VPhysXBodyPart_t_m_flAngularDamping(_a0, _a1) } }
unsafe extern "C" fn s2494(_a0: usize) -> f32 { hit(2494); unsafe { crate::impls::Get__VPhysXBodyPart_t_m_flGravityScale(_a0) } }
unsafe extern "C" fn s2495(_a0: usize, _a1: f32) { hit(2495); unsafe { crate::impls::Set__VPhysXBodyPart_t_m_flGravityScale(_a0, _a1) } }
unsafe extern "C" fn s2496(_a0: usize) -> i32 { hit(2496); unsafe { crate::impls::Get__VPhysXBodyPart_t_m_bOverrideMassCenter(_a0) } }
unsafe extern "C" fn s2497(_a0: usize, _a1: i32) { hit(2497); unsafe { crate::impls::Set__VPhysXBodyPart_t_m_bOverrideMassCenter(_a0, _a1) } }
unsafe extern "C" fn s2498(_a0: usize) -> S_Vector3 { hit(2498); unsafe { crate::impls::Get__VPhysXBodyPart_t_m_vMassCenterOverride(_a0) } }
unsafe extern "C" fn s2499(_a0: usize, _a1: usize) { hit(2499); unsafe { crate::impls::Set__VPhysXBodyPart_t_m_vMassCenterOverride(_a0, _a1) } }
unsafe extern "C" fn s2500(_a0: usize) -> f32 { hit(2500); crate::state::get::<f32>(_a0, 110) }
unsafe extern "C" fn s2501(_a0: usize) -> f32 { hit(2501); crate::state::get::<f32>(_a0, 111) }
unsafe extern "C" fn s2502(_a0: usize) -> f32 { hit(2502); crate::state::get::<f32>(_a0, 112) }
unsafe extern "C" fn s2503(_a0: usize) -> f32 { hit(2503); crate::state::get::<f32>(_a0, 113) }
unsafe extern "C" fn s2504(_a0: usize) -> f32 { hit(2504); crate::state::get::<f32>(_a0, 114) }
unsafe extern "C" fn s2505(_a0: usize) -> f32 { hit(2505); crate::state::get::<f32>(_a0, 115) }
unsafe extern "C" fn s2506(_a0: usize, _a1: f32) { hit(2506); crate::state::set(_a0, 110, _a1) }
unsafe extern "C" fn s2507(_a0: usize, _a1: f32) { hit(2507); crate::state::set(_a0, 111, _a1) }
unsafe extern "C" fn s2508(_a0: usize, _a1: f32) { hit(2508); crate::state::set(_a0, 112, _a1) }
unsafe extern "C" fn s2509(_a0: usize, _a1: f32) { hit(2509); crate::state::set(_a0, 113, _a1) }
unsafe extern "C" fn s2510(_a0: usize, _a1: f32) { hit(2510); crate::state::set(_a0, 114, _a1) }
unsafe extern "C" fn s2511(_a0: usize, _a1: f32) { hit(2511); crate::state::set(_a0, 115, _a1) }
unsafe extern "C" fn s2512(_a0: usize) -> u16 { hit(2512); crate::state::get::<u16>(_a0, 116) }
unsafe extern "C" fn s2513(_a0: usize, _a1: u16) { hit(2513); crate::state::set(_a0, 116, _a1) }
unsafe extern "C" fn s2514(_a0: usize) -> u16 { hit(2514); crate::state::get::<u16>(_a0, 117) }
unsafe extern "C" fn s2515(_a0: usize, _a1: u16) { hit(2515); crate::state::set(_a0, 117, _a1) }
unsafe extern "C" fn s2516(_a0: usize) -> u16 { hit(2516); crate::state::get::<u16>(_a0, 118) }
unsafe extern "C" fn s2517(_a0: usize, _a1: u16) { hit(2517); crate::state::set(_a0, 118, _a1) }
unsafe extern "C" fn s2518(_a0: usize) -> u16 { hit(2518); crate::state::get::<u16>(_a0, 119) }
unsafe extern "C" fn s2519(_a0: usize, _a1: u16) { hit(2519); crate::state::set(_a0, 119, _a1) }
unsafe extern "C" fn s2520(_a0: usize) -> i32 { hit(2520); crate::state::get::<i32>(_a0, 120) }
unsafe extern "C" fn s2521(_a0: usize, _a1: i32) { hit(2521); crate::state::set(_a0, 120, _a1) }
unsafe extern "C" fn s2522(_a0: usize) -> i32 { hit(2522); crate::state::get::<i32>(_a0, 121) }
unsafe extern "C" fn s2523(_a0: usize, _a1: i32) { hit(2523); crate::state::set(_a0, 121, _a1) }
unsafe extern "C" fn s2524(_a0: usize) -> i32 { hit(2524); crate::state::get::<i32>(_a0, 122) }
unsafe extern "C" fn s2525(_a0: usize, _a1: i32) { hit(2525); crate::state::set(_a0, 122, _a1) }
unsafe extern "C" fn s2526(_a0: usize) -> S_Vector3 { hit(2526); crate::state::get::<S_Vector3>(_a0, 123) }
unsafe extern "C" fn s2527(_a0: usize, _a1: usize) { hit(2527); unsafe { crate::state::set_from::<S_Vector3>(_a0, 123, _a1) } }
unsafe extern "C" fn s2528(_a0: usize) -> f32 { hit(2528); crate::state::get::<f32>(_a0, 124) }
unsafe extern "C" fn s2529(_a0: usize, _a1: f32) { hit(2529); crate::state::set(_a0, 124, _a1) }
unsafe extern "C" fn s2530(_a0: usize) -> i32 { hit(2530); crate::state::get::<i32>(_a0, 125) }
unsafe extern "C" fn s2531(_a0: usize, _a1: i32) { hit(2531); crate::state::set(_a0, 125, _a1) }
unsafe extern "C" fn s2532(_a0: usize) -> i32 { hit(2532); crate::state::get::<i32>(_a0, 126) }
unsafe extern "C" fn s2533(_a0: usize, _a1: i32) { hit(2533); crate::state::set(_a0, 126, _a1) }
unsafe extern "C" fn s2534(_a0: usize) -> i32 { hit(2534); crate::state::get::<i32>(_a0, 127) }
unsafe extern "C" fn s2535(_a0: usize, _a1: i32) { hit(2535); crate::state::set(_a0, 127, _a1) }
unsafe extern "C" fn s2536(_a0: usize) -> S_Vector3 { hit(2536); crate::state::get::<S_Vector3>(_a0, 128) }
unsafe extern "C" fn s2537(_a0: usize, _a1: usize) { hit(2537); unsafe { crate::state::set_from::<S_Vector3>(_a0, 128, _a1) } }
unsafe extern "C" fn s2538(_a0: usize) -> f32 { hit(2538); crate::state::get::<f32>(_a0, 129) }
unsafe extern "C" fn s2539(_a0: usize, _a1: f32) { hit(2539); crate::state::set(_a0, 129, _a1) }
unsafe extern "C" fn s2540(_a0: usize) -> f32 { hit(2540); crate::state::get::<f32>(_a0, 130) }
unsafe extern "C" fn s2541(_a0: usize, _a1: f32) { hit(2541); crate::state::set(_a0, 130, _a1) }
unsafe extern "C" fn s2542(_a0: usize) -> f32 { hit(2542); crate::state::get::<f32>(_a0, 131) }
unsafe extern "C" fn s2543(_a0: usize, _a1: f32) { hit(2543); crate::state::set(_a0, 131, _a1) }
unsafe extern "C" fn s2544(_a0: usize) -> f32 { hit(2544); crate::state::get::<f32>(_a0, 132) }
unsafe extern "C" fn s2545(_a0: usize, _a1: f32) { hit(2545); crate::state::set(_a0, 132, _a1) }
unsafe extern "C" fn s2546(_a0: usize) -> f32 { hit(2546); crate::state::get::<f32>(_a0, 133) }
unsafe extern "C" fn s2547(_a0: usize, _a1: f32) { hit(2547); crate::state::set(_a0, 133, _a1) }
unsafe extern "C" fn s2548(_a0: usize) -> f32 { hit(2548); crate::state::get::<f32>(_a0, 134) }
unsafe extern "C" fn s2549(_a0: usize, _a1: f32) { hit(2549); crate::state::set(_a0, 134, _a1) }
unsafe extern "C" fn s2550(_a0: usize) -> f32 { hit(2550); crate::state::get::<f32>(_a0, 135) }
unsafe extern "C" fn s2551(_a0: usize, _a1: f32) { hit(2551); crate::state::set(_a0, 135, _a1) }
unsafe extern "C" fn s2552(_a0: usize) -> i32 { hit(2552); crate::state::get::<i32>(_a0, 136) }
unsafe extern "C" fn s2553(_a0: usize, _a1: i32) { hit(2553); crate::state::set(_a0, 136, _a1) }
unsafe extern "C" fn s2554(_a0: usize) -> i32 { hit(2554); crate::state::get::<i32>(_a0, 137) }
unsafe extern "C" fn s2555(_a0: usize, _a1: i32) { hit(2555); crate::state::set(_a0, 137, _a1) }
unsafe extern "C" fn s2556(_a0: usize) -> f32 { hit(2556); crate::state::get::<f32>(_a0, 138) }
unsafe extern "C" fn s2557(_a0: usize, _a1: f32) { hit(2557); crate::state::set(_a0, 138, _a1) }
unsafe extern "C" fn s2558(_a0: usize) -> f32 { hit(2558); crate::state::get::<f32>(_a0, 139) }
unsafe extern "C" fn s2559(_a0: usize, _a1: f32) { hit(2559); crate::state::set(_a0, 139, _a1) }
unsafe extern "C" fn s2560(_a0: usize) -> S_Rotation { hit(2560); crate::state::get::<S_Rotation>(_a0, 140) }
unsafe extern "C" fn s2561(_a0: usize, _a1: usize) { hit(2561); unsafe { crate::state::set_from::<S_Rotation>(_a0, 140, _a1) } }
unsafe extern "C" fn s2562(_a0: usize) -> i32 { hit(2562); crate::state::get::<i32>(_a0, 141) }
unsafe extern "C" fn s2563(_a0: usize, _a1: i32) { hit(2563); crate::state::set(_a0, 141, _a1) }
unsafe extern "C" fn s2564(_a0: usize) -> f32 { hit(2564); crate::state::get::<f32>(_a0, 142) }
unsafe extern "C" fn s2565(_a0: usize, _a1: f32) { hit(2565); crate::state::set(_a0, 142, _a1) }
unsafe extern "C" fn s2566(_a0: usize) -> S_Transform { hit(2566); crate::state::get::<S_Transform>(_a0, 143) }
unsafe extern "C" fn s2567(_a0: usize, _a1: usize) { hit(2567); unsafe { crate::state::set_from::<S_Transform>(_a0, 143, _a1) } }
unsafe extern "C" fn s2568(_a0: usize) -> S_Transform { hit(2568); crate::state::get::<S_Transform>(_a0, 144) }
unsafe extern "C" fn s2569(_a0: usize, _a1: usize) { hit(2569); unsafe { crate::state::set_from::<S_Transform>(_a0, 144, _a1) } }
unsafe extern "C" fn s2570() -> i32 { hit(2570); unsafe { crate::impls::VoiceGlue_GetRecordingDeviceCount() } }
unsafe extern "C" fn s2571(_a0: i32) -> S_Sandbox_InteropData { hit(2571); unsafe { crate::impls::VoiceGlue_GetRecordingDeviceName(_a0) } }
unsafe extern "C" fn s2572() -> S_Sandbox_InteropData { hit(2572); unsafe { crate::impls::VoiceGlue_GetDefaultRecordingDeviceName() } }
unsafe extern "C" fn s2573(_a0: usize, _a1: i32) -> usize { hit(2573); unsafe { crate::impls::VoiceGlue_OpenCapture(_a0, _a1) } }
unsafe extern "C" fn s2574(_a0: usize) { hit(2574); unsafe { crate::impls::VoiceGlue_CloseCapture(_a0) } }
unsafe extern "C" fn s2575(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(2575); unsafe { crate::impls::VoiceGlue_ReadCapture(_a0, _a1, _a2) } }
unsafe extern "C" fn s2576(_a0: i32, _a1: i32) -> usize { hit(2576); unsafe { crate::impls::VoiceGlue_CreateEncoder(_a0, _a1) } }
unsafe extern "C" fn s2577(_a0: usize) { hit(2577); unsafe { crate::impls::VoiceGlue_DestroyEncoder(_a0) } }
unsafe extern "C" fn s2578(_a0: usize, _a1: usize, _a2: i32, _a3: usize, _a4: i32) -> i32 { hit(2578); unsafe { crate::impls::VoiceGlue_Encode(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2579(_a0: i32) -> usize { hit(2579); unsafe { crate::impls::VoiceGlue_CreateDecoder(_a0) } }
unsafe extern "C" fn s2580(_a0: usize) { hit(2580); unsafe { crate::impls::VoiceGlue_DestroyDecoder(_a0) } }
unsafe extern "C" fn s2581(_a0: usize, _a1: usize, _a2: i32, _a3: usize, _a4: i32) -> i32 { hit(2581); unsafe { crate::impls::VoiceGlue_Decode(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s2582() -> S_Sandbox_InteropData { hit(2582); crate::trace::text(0) }
unsafe extern "C" fn s2583() { hit(2583);  }
unsafe extern "C" fn s2584() { hit(2584); unsafe { crate::impls::g_pngnSrvcMgr_ExitMainLoop() } }
unsafe extern "C" fn s2585(_a0: usize, _a1: usize) -> S_Sandbox_InteropData { hit(2585); crate::trace::text(unsafe { crate::impls::g_pFllFlSystm_GetSymLink(_a0, _a1) }) }
unsafe extern "C" fn s2586(_a0: usize, _a1: usize, _a2: usize) { hit(2586); unsafe { crate::impls::g_pFllFlSystm_AddSymLink(_a0, _a1, _a2) } }
unsafe extern "C" fn s2587(_a0: usize, _a1: usize) { hit(2587); unsafe { crate::impls::g_pFllFlSystm_RemoveSymLink(_a0, _a1) } }
unsafe extern "C" fn s2588(_a0: usize, _a1: usize) -> i32 { hit(2588); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2589(_a0: i32) { hit(2589); unsafe { crate::impls::g_pFllFlSystm_ResetProjectPaths(_a0) } }
unsafe extern "C" fn s2590(_a0: usize, _a1: usize) { hit(2590); unsafe { crate::impls::g_pFllFlSystm_AddProjectPath(_a0, _a1) } }
unsafe extern "C" fn s2591(_a0: usize, _a1: usize) { hit(2591); unsafe { crate::impls::g_pFllFlSystm_AddCloudPath(_a0, _a1) } }
unsafe extern "C" fn s2592(_a0: usize) { hit(2592);  }
unsafe extern "C" fn s2593(_a0: usize) { hit(2593);  }
unsafe extern "C" fn s2594(_a0: usize) { hit(2594);  }
unsafe extern "C" fn s2595(_a0: i32) { hit(2595);  }
unsafe extern "C" fn s2596(_a0: usize, _a1: usize, _a2: i32) -> usize { hit(2596); unsafe { crate::impls::g_pMtrlSystm2_CreateRawMaterial(_a0, _a1, _a2) } }
unsafe extern "C" fn s2597(_a0: usize, _a1: i32, _a2: i32) -> usize { hit(2597); unsafe { crate::impls::g_pMtrlSystm2_CreateProceduralMaterialCopy(_a0, _a1, _a2) } }
unsafe extern "C" fn s2598(_a0: usize, _a1: usize) { hit(2598);  }
unsafe extern "C" fn s2599() -> i32 { hit(2599); unsafe { crate::impls::g_pPhysicsSystem_NumWorlds() } }
unsafe extern "C" fn s2600(_a0: i32) -> i32 { hit(2600); unsafe { crate::impls::g_pPhysicsSystem_CreateWorldWithThreading(_a0) } }
unsafe extern "C" fn s2601(_a0: usize) { hit(2601); unsafe { crate::impls::g_pPhysicsSystem_DestroyWorld(_a0) } }
unsafe extern "C" fn s2602() -> usize { hit(2602); unsafe { crate::impls::g_pPhysicsSystem_GetSurfacePropertyController() } }
unsafe extern "C" fn s2603(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: i32, _a7: i32, _a8: f32, _a9: f32) -> i32 { hit(2603); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2604(_a0: usize) -> usize { hit(2604); crate::trace::object(2604) }
unsafe extern "C" fn s2605(_a0: usize) { hit(2605); unsafe { crate::impls::g_pPhysicsSystem_UpdateSurfaceProperties(_a0) } }
unsafe extern "C" fn s2606(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(2606); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2607(_a0: usize, _a1: usize) -> i32 { hit(2607); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2608(_a0: usize, _a1: usize, _a2: i32) -> S_Sandbox_InteropData { hit(2608); crate::trace::text(0) }
unsafe extern "C" fn s2609(_a0: usize) -> i32 { hit(2609); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2610(_a0: usize, _a1: usize, _a2: usize, _a3: u32, _a4: usize, _a5: usize, _a6: usize) -> i32 { hit(2610); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2611(_a0: usize, _a1: i32) { hit(2611);  }
unsafe extern "C" fn s2612() { hit(2612);  }
unsafe extern "C" fn s2613(_a0: usize) -> i32 { hit(2613); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2614() { hit(2614);  }
unsafe extern "C" fn s2615() -> usize { hit(2615); crate::trace::object(2615) }
unsafe extern "C" fn s2616(_a0: usize) -> S_Sandbox_InteropData { hit(2616); crate::trace::text(0) }
unsafe extern "C" fn s2617(_a0: usize) -> i32 { hit(2617); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2618(_a0: usize, _a1: usize, _a2: u32) -> i64 { hit(2618); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2619(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(2619); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2620() { hit(2620);  }
unsafe extern "C" fn s2621() { hit(2621);  }
unsafe extern "C" fn s2622(_a0: usize) -> i32 { hit(2622); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2623() -> i32 { hit(2623); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2624() -> i32 { hit(2624); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2625() -> i32 { hit(2625); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2626() { hit(2626);  }
unsafe extern "C" fn s2627(_a0: usize, _a1: i32) { hit(2627);  }
unsafe extern "C" fn s2628(_a0: usize) -> usize { hit(2628); crate::trace::object(2628) }
unsafe extern "C" fn s2629(_a0: usize) { hit(2629);  }
unsafe extern "C" fn s2630(_a0: usize) { hit(2630);  }
unsafe extern "C" fn s2631(_a0: usize) -> i32 { hit(2631); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2632(_a0: usize) { hit(2632);  }
unsafe extern "C" fn s2633(_a0: usize, _a1: usize) -> i32 { hit(2633); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2634(_a0: usize, _a1: usize) -> i32 { hit(2634); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2635(_a0: S_System_Guid, _a1: usize) -> S_Sandbox_InteropData { hit(2635); crate::trace::text(0) }
unsafe extern "C" fn s2636(_a0: S_System_Guid) -> S_Sandbox_InteropData { hit(2636); crate::trace::text(0) }
unsafe extern "C" fn s2637(_a0: usize) -> i32 { hit(2637); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2638(_a0: usize, _a1: usize, _a2: usize) { hit(2638);  }
unsafe extern "C" fn s2639(_a0: usize, _a1: usize, _a2: usize) { hit(2639);  }
unsafe extern "C" fn s2640(_a0: usize, _a1: usize) { hit(2640); unsafe { crate::impls::global_Plat_MessageBox(_a0, _a1) } }
unsafe extern "C" fn s2641(_a0: usize) -> i32 { hit(2641); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2642(_a0: usize) { hit(2642);  }
unsafe extern "C" fn s2643(_a0: usize) { hit(2643); unsafe { crate::impls::global_Plat_SetCurrentDirectory(_a0) } }
unsafe extern "C" fn s2644() -> u64 { hit(2644); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2645(_a0: u64) { hit(2645);  }
unsafe extern "C" fn s2646(_a0: i64) { hit(2646);  }
unsafe extern "C" fn s2647() -> i32 { hit(2647); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2648() -> i32 { hit(2648); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2649(_a0: usize) -> i32 { hit(2649); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2650() { hit(2650);  }
unsafe extern "C" fn s2651(_a0: i32) { hit(2651); unsafe { crate::impls::global_Plat_ExitProcess(_a0) } }
unsafe extern "C" fn s2652() -> S_Sandbox_InteropData { hit(2652); crate::trace::text(unsafe { crate::impls::global_GetGameRootFolder() }) }
unsafe extern "C" fn s2653() -> S_Sandbox_InteropData { hit(2653); crate::trace::text(0) }
unsafe extern "C" fn s2654() -> i32 { hit(2654); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2655(_a0: usize) -> i32 { hit(2655); unsafe { crate::impls::global_SourceEngineInitStartupWindow(_a0) } }
unsafe extern "C" fn s2656(_a0: usize, _a1: usize) -> i32 { hit(2656); unsafe { crate::impls::global_SourceEnginePreInit(_a0, _a1) } }
unsafe extern "C" fn s2657(_a0: usize) -> i32 { hit(2657); unsafe { crate::impls::global_SourceEngineInit(_a0) } }
unsafe extern "C" fn s2658(_a0: usize, _a1: i32) -> i32 { hit(2658); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2659() { hit(2659);  }
unsafe extern "C" fn s2660(_a0: usize, _a1: f64, _a2: f64) -> i32 { hit(2660); unsafe { crate::impls::global_SourceEngineFrame(_a0, _a1, _a2) } }
unsafe extern "C" fn s2661(_a0: usize, _a1: i32) { hit(2661);  }
unsafe extern "C" fn s2662() -> i32 { hit(2662); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2663() { hit(2663);  }
unsafe extern "C" fn s2664(_a0: usize) -> S_b2WorldId { hit(2664); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2665(_a0: S_b2WorldId, _a1: usize) -> S_b2BodyId { hit(2665); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2666(_a0: S_b2BodyId, _a1: usize, _a2: usize) -> S_b2ShapeId { hit(2666); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2667(_a0: S_b2BodyId, _a1: usize, _a2: usize) -> S_b2ShapeId { hit(2667); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2668(_a0: S_b2BodyId, _a1: usize, _a2: usize) -> S_b2ShapeId { hit(2668); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2669(_a0: S_b2BodyId, _a1: usize, _a2: usize) -> S_b2ShapeId { hit(2669); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2670(_a0: S_b2BodyId, _a1: usize) -> S_b2ChainId { hit(2670); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2671(_a0: S_b2WorldId, _a1: usize) -> S_b2JointId { hit(2671); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2672(_a0: S_b2WorldId, _a1: usize) -> S_b2JointId { hit(2672); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2673(_a0: S_b2WorldId, _a1: usize) -> S_b2JointId { hit(2673); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2674(_a0: S_b2WorldId, _a1: usize) -> S_b2JointId { hit(2674); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2675(_a0: S_b2WorldId, _a1: usize) -> S_b2JointId { hit(2675); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2676(_a0: S_b2WorldId, _a1: usize) -> S_b2JointId { hit(2676); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2677(_a0: S_b2WorldId, _a1: usize) -> S_b2JointId { hit(2677); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2678(_a0: S_b2WorldId, _a1: usize) { hit(2678);  }
unsafe extern "C" fn s2679(_a0: S_b2WorldId) { hit(2679);  }
unsafe extern "C" fn s2680(_a0: f32) { hit(2680);  }
unsafe extern "C" fn s2681() -> f32 { hit(2681); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2682(_a0: S_b2WorldId) -> i32 { hit(2682); 1 }
unsafe extern "C" fn s2683(_a0: S_b2WorldId, _a1: f32, _a2: i32) { hit(2683);  }
unsafe extern "C" fn s2684(_a0: S_b2WorldId, _a1: usize) { hit(2684);  }
unsafe extern "C" fn s2685(_a0: S_b2WorldId) -> S_b2BodyEvents { hit(2685); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2686(_a0: S_b2WorldId) -> S_b2SensorEvents { hit(2686); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2687(_a0: S_b2WorldId) -> S_b2ContactEvents { hit(2687); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2688(_a0: S_b2WorldId) -> S_b2JointEvents { hit(2688); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2689(_a0: S_b2WorldId, _a1: usize, _a2: usize, _a3: usize, _a4: usize) -> S_b2TreeStats { hit(2689); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2690(_a0: S_b2WorldId, _a1: usize, _a2: usize, _a3: usize, _a4: usize) -> S_b2TreeStats { hit(2690); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2691(_a0: S_b2WorldId, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize) -> S_b2TreeStats { hit(2691); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2692(_a0: S_b2WorldId, _a1: usize, _a2: usize, _a3: usize) -> S_b2RayResult { hit(2692); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2693(_a0: S_b2WorldId, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize) -> S_b2TreeStats { hit(2693); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2694(_a0: S_b2WorldId, _a1: usize, _a2: usize, _a3: usize) -> f32 { hit(2694); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2695(_a0: S_b2WorldId, _a1: usize, _a2: usize, _a3: usize, _a4: usize) { hit(2695);  }
unsafe extern "C" fn s2696(_a0: S_b2WorldId, _a1: i32) { hit(2696);  }
unsafe extern "C" fn s2697(_a0: S_b2WorldId) -> i32 { hit(2697); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2698(_a0: S_b2WorldId, _a1: i32) { hit(2698);  }
unsafe extern "C" fn s2699(_a0: S_b2WorldId) -> i32 { hit(2699); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2700(_a0: S_b2WorldId, _a1: f32) { hit(2700);  }
unsafe extern "C" fn s2701(_a0: S_b2WorldId) -> f32 { hit(2701); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2702(_a0: S_b2WorldId, _a1: f32) { hit(2702);  }
unsafe extern "C" fn s2703(_a0: S_b2WorldId) -> f32 { hit(2703); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2704(_a0: S_b2WorldId, _a1: usize, _a2: usize) { hit(2704);  }
unsafe extern "C" fn s2705(_a0: S_b2WorldId, _a1: usize, _a2: usize) { hit(2705);  }
unsafe extern "C" fn s2706(_a0: S_b2WorldId, _a1: usize) { hit(2706);  }
unsafe extern "C" fn s2707(_a0: S_b2WorldId) -> S_b2Vec2 { hit(2707); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2708(_a0: S_b2WorldId, _a1: f32, _a2: f32, _a3: f32) { hit(2708);  }
unsafe extern "C" fn s2709(_a0: S_b2WorldId, _a1: f32) { hit(2709);  }
unsafe extern "C" fn s2710(_a0: S_b2WorldId) -> f32 { hit(2710); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2711(_a0: S_b2WorldId, _a1: f32) { hit(2711);  }
unsafe extern "C" fn s2712(_a0: S_b2WorldId) -> f32 { hit(2712); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2713(_a0: S_b2WorldId, _a1: i32) { hit(2713);  }
unsafe extern "C" fn s2714(_a0: S_b2WorldId) -> i32 { hit(2714); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2715(_a0: S_b2WorldId) -> i32 { hit(2715); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2716(_a0: S_b2WorldId) -> S_b2Profile { hit(2716); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2717(_a0: S_b2WorldId) -> S_b2Counters { hit(2717); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2718(_a0: S_b2WorldId, _a1: usize) { hit(2718);  }
unsafe extern "C" fn s2719(_a0: S_b2WorldId) -> usize { hit(2719); crate::trace::object(2719) }
unsafe extern "C" fn s2720(_a0: S_b2WorldId, _a1: usize) { hit(2720);  }
unsafe extern "C" fn s2721(_a0: S_b2WorldId, _a1: usize) { hit(2721);  }
unsafe extern "C" fn s2722(_a0: S_b2WorldId) { hit(2722);  }
unsafe extern "C" fn s2723(_a0: S_b2WorldId) { hit(2723);  }
unsafe extern "C" fn s2724(_a0: S_b2WorldId, _a1: i32) { hit(2724);  }
unsafe extern "C" fn s2725(_a0: S_b2WorldId) -> S_b2Capacity { hit(2725); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2726(_a0: S_b2WorldId) -> i32 { hit(2726); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2727(_a0: S_b2WorldId, _a1: i32) { hit(2727);  }
unsafe extern "C" fn s2728(_a0: S_b2BodyId) { hit(2728);  }
unsafe extern "C" fn s2729(_a0: S_b2BodyId) -> i32 { hit(2729); 1 }
unsafe extern "C" fn s2730(_a0: S_b2BodyId) -> i64 { hit(2730); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2731(_a0: S_b2BodyId, _a1: i64) { hit(2731);  }
unsafe extern "C" fn s2732(_a0: S_b2BodyId, _a1: usize) { hit(2732);  }
unsafe extern "C" fn s2733(_a0: S_b2BodyId) -> S_Sandbox_InteropData { hit(2733); crate::trace::text(0) }
unsafe extern "C" fn s2734(_a0: S_b2BodyId, _a1: usize) { hit(2734);  }
unsafe extern "C" fn s2735(_a0: S_b2BodyId) -> usize { hit(2735); crate::trace::object(2735) }
unsafe extern "C" fn s2736(_a0: S_b2BodyId) -> S_b2Vec2 { hit(2736); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2737(_a0: S_b2BodyId) -> S_b2Rot { hit(2737); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2738(_a0: S_b2BodyId) -> S_b2Transform { hit(2738); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2739(_a0: S_b2BodyId, _a1: usize, _a2: usize) { hit(2739);  }
unsafe extern "C" fn s2740(_a0: S_b2BodyId, _a1: usize) -> S_b2Vec2 { hit(2740); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2741(_a0: S_b2BodyId, _a1: usize) -> S_b2Vec2 { hit(2741); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2742(_a0: S_b2BodyId, _a1: usize) -> S_b2Vec2 { hit(2742); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2743(_a0: S_b2BodyId, _a1: usize) -> S_b2Vec2 { hit(2743); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2744(_a0: S_b2BodyId) -> S_b2Vec2 { hit(2744); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2745(_a0: S_b2BodyId) -> f32 { hit(2745); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2746(_a0: S_b2BodyId, _a1: usize) { hit(2746);  }
unsafe extern "C" fn s2747(_a0: S_b2BodyId, _a1: f32) { hit(2747);  }
unsafe extern "C" fn s2748(_a0: S_b2BodyId, _a1: usize, _a2: f32, _a3: i32) { hit(2748);  }
unsafe extern "C" fn s2749(_a0: S_b2BodyId, _a1: usize) -> S_b2Vec2 { hit(2749); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2750(_a0: S_b2BodyId, _a1: usize) -> S_b2Vec2 { hit(2750); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2751(_a0: S_b2BodyId, _a1: usize, _a2: usize, _a3: i32) { hit(2751);  }
unsafe extern "C" fn s2752(_a0: S_b2BodyId, _a1: usize, _a2: i32) { hit(2752);  }
unsafe extern "C" fn s2753(_a0: S_b2BodyId, _a1: f32, _a2: i32) { hit(2753);  }
unsafe extern "C" fn s2754(_a0: S_b2BodyId) { hit(2754);  }
unsafe extern "C" fn s2755(_a0: S_b2BodyId, _a1: usize, _a2: usize, _a3: i32) { hit(2755);  }
unsafe extern "C" fn s2756(_a0: S_b2BodyId, _a1: usize, _a2: i32) { hit(2756);  }
unsafe extern "C" fn s2757(_a0: S_b2BodyId, _a1: f32, _a2: i32) { hit(2757);  }
unsafe extern "C" fn s2758(_a0: S_b2BodyId) -> f32 { hit(2758); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2759(_a0: S_b2BodyId) -> f32 { hit(2759); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2760(_a0: S_b2BodyId) -> S_b2Vec2 { hit(2760); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2761(_a0: S_b2BodyId) -> S_b2Vec2 { hit(2761); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2762(_a0: S_b2BodyId, _a1: usize) { hit(2762);  }
unsafe extern "C" fn s2763(_a0: S_b2BodyId) -> S_b2MassData { hit(2763); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2764(_a0: S_b2BodyId) { hit(2764);  }
unsafe extern "C" fn s2765(_a0: S_b2BodyId, _a1: f32) { hit(2765);  }
unsafe extern "C" fn s2766(_a0: S_b2BodyId) -> f32 { hit(2766); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2767(_a0: S_b2BodyId, _a1: f32) { hit(2767);  }
unsafe extern "C" fn s2768(_a0: S_b2BodyId) -> f32 { hit(2768); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2769(_a0: S_b2BodyId, _a1: f32) { hit(2769);  }
unsafe extern "C" fn s2770(_a0: S_b2BodyId) -> f32 { hit(2770); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2771(_a0: S_b2BodyId) -> i32 { hit(2771); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2772(_a0: S_b2BodyId, _a1: i32) { hit(2772);  }
unsafe extern "C" fn s2773(_a0: S_b2BodyId) { hit(2773);  }
unsafe extern "C" fn s2774(_a0: S_b2BodyId, _a1: i32) { hit(2774);  }
unsafe extern "C" fn s2775(_a0: S_b2BodyId) -> i32 { hit(2775); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2776(_a0: S_b2BodyId, _a1: f32) { hit(2776);  }
unsafe extern "C" fn s2777(_a0: S_b2BodyId) -> f32 { hit(2777); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2778(_a0: S_b2BodyId) -> i32 { hit(2778); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2779(_a0: S_b2BodyId) { hit(2779);  }
unsafe extern "C" fn s2780(_a0: S_b2BodyId) { hit(2780);  }
unsafe extern "C" fn s2781(_a0: S_b2BodyId, _a1: S_b2MotionLocks) { hit(2781);  }
unsafe extern "C" fn s2782(_a0: S_b2BodyId) -> S_b2MotionLocks { hit(2782); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2783(_a0: S_b2BodyId, _a1: i32) { hit(2783);  }
unsafe extern "C" fn s2784(_a0: S_b2BodyId) -> i32 { hit(2784); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2785(_a0: S_b2BodyId, _a1: i32) { hit(2785);  }
unsafe extern "C" fn s2786(_a0: S_b2BodyId, _a1: i32) { hit(2786);  }
unsafe extern "C" fn s2787(_a0: S_b2BodyId) -> S_b2WorldId { hit(2787); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2788(_a0: S_b2BodyId) -> i32 { hit(2788); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2789(_a0: S_b2BodyId, _a1: usize, _a2: i32) -> i32 { hit(2789); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2790(_a0: S_b2BodyId) -> i32 { hit(2790); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2791(_a0: S_b2BodyId, _a1: usize, _a2: i32) -> i32 { hit(2791); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2792(_a0: S_b2BodyId) -> i32 { hit(2792); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2793(_a0: S_b2BodyId, _a1: usize, _a2: i32) -> i32 { hit(2793); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2794(_a0: S_b2BodyId) -> S_b2AABB { hit(2794); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2795(_a0: S_b2ShapeId, _a1: i32) { hit(2795);  }
unsafe extern "C" fn s2796(_a0: S_b2ShapeId) -> i32 { hit(2796); 1 }
unsafe extern "C" fn s2797(_a0: S_b2ShapeId) -> i64 { hit(2797); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2798(_a0: S_b2ShapeId) -> S_b2BodyId { hit(2798); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2799(_a0: S_b2ShapeId) -> S_b2WorldId { hit(2799); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2800(_a0: S_b2ShapeId) -> i32 { hit(2800); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2801(_a0: S_b2ShapeId, _a1: usize) { hit(2801);  }
unsafe extern "C" fn s2802(_a0: S_b2ShapeId) -> usize { hit(2802); crate::trace::object(2802) }
unsafe extern "C" fn s2803(_a0: S_b2ShapeId, _a1: f32, _a2: i32) { hit(2803);  }
unsafe extern "C" fn s2804(_a0: S_b2ShapeId) -> f32 { hit(2804); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2805(_a0: S_b2ShapeId, _a1: f32) { hit(2805);  }
unsafe extern "C" fn s2806(_a0: S_b2ShapeId) -> f32 { hit(2806); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2807(_a0: S_b2ShapeId, _a1: f32) { hit(2807);  }
unsafe extern "C" fn s2808(_a0: S_b2ShapeId) -> f32 { hit(2808); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2809(_a0: S_b2ShapeId, _a1: u64) { hit(2809);  }
unsafe extern "C" fn s2810(_a0: S_b2ShapeId) -> u64 { hit(2810); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2811(_a0: S_b2ShapeId, _a1: usize) { hit(2811);  }
unsafe extern "C" fn s2812(_a0: S_b2ShapeId) -> S_b2SurfaceMaterial { hit(2812); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2813(_a0: S_b2ShapeId) -> S_b2Filter { hit(2813); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2814(_a0: S_b2ShapeId, _a1: usize) { hit(2814);  }
unsafe extern "C" fn s2815(_a0: S_b2ShapeId, _a1: i32) { hit(2815);  }
unsafe extern "C" fn s2816(_a0: S_b2ShapeId) -> i32 { hit(2816); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2817(_a0: S_b2ShapeId, _a1: i32) { hit(2817);  }
unsafe extern "C" fn s2818(_a0: S_b2ShapeId) -> i32 { hit(2818); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2819(_a0: S_b2ShapeId, _a1: i32) { hit(2819);  }
unsafe extern "C" fn s2820(_a0: S_b2ShapeId) -> i32 { hit(2820); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2821(_a0: S_b2ShapeId, _a1: i32) { hit(2821);  }
unsafe extern "C" fn s2822(_a0: S_b2ShapeId) -> i32 { hit(2822); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2823(_a0: S_b2ShapeId, _a1: usize) -> i32 { hit(2823); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2824(_a0: S_b2ShapeId, _a1: usize) -> S_b2CastOutput { hit(2824); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2825(_a0: S_b2ShapeId) -> S_b2Circle { hit(2825); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2826(_a0: S_b2ShapeId) -> S_b2Segment { hit(2826); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2827(_a0: S_b2ShapeId) -> S_b2ChainSegment { hit(2827); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2828(_a0: S_b2ShapeId) -> S_b2Capsule { hit(2828); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2829(_a0: S_b2ShapeId) -> S_b2Polygon { hit(2829); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2830(_a0: S_b2ShapeId, _a1: usize) { hit(2830);  }
unsafe extern "C" fn s2831(_a0: S_b2ShapeId, _a1: usize) { hit(2831);  }
unsafe extern "C" fn s2832(_a0: S_b2ShapeId, _a1: usize) { hit(2832);  }
unsafe extern "C" fn s2833(_a0: S_b2ShapeId, _a1: usize) { hit(2833);  }
unsafe extern "C" fn s2834(_a0: S_b2ShapeId) -> S_b2ChainId { hit(2834); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2835(_a0: S_b2ShapeId) -> i32 { hit(2835); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2836(_a0: S_b2ShapeId, _a1: usize, _a2: i32) -> i32 { hit(2836); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2837(_a0: S_b2ShapeId) -> i32 { hit(2837); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2838(_a0: S_b2ShapeId, _a1: usize, _a2: i32) -> i32 { hit(2838); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2839(_a0: S_b2ShapeId) -> S_b2AABB { hit(2839); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2840(_a0: S_b2ShapeId) -> S_b2MassData { hit(2840); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2841(_a0: S_b2ShapeId, _a1: usize) -> S_b2Vec2 { hit(2841); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2842(_a0: S_b2ShapeId, _a1: usize, _a2: f32, _a3: f32, _a4: i32) { hit(2842);  }
unsafe extern "C" fn s2843(_a0: S_b2ChainId) { hit(2843);  }
unsafe extern "C" fn s2844(_a0: S_b2ChainId) -> S_b2WorldId { hit(2844); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2845(_a0: S_b2ChainId) -> i32 { hit(2845); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2846(_a0: S_b2ChainId, _a1: usize, _a2: i32) -> i32 { hit(2846); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2847(_a0: S_b2ChainId) -> i32 { hit(2847); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2848(_a0: S_b2ChainId, _a1: usize, _a2: i32) { hit(2848);  }
unsafe extern "C" fn s2849(_a0: S_b2ChainId, _a1: i32) -> S_b2SurfaceMaterial { hit(2849); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2850(_a0: S_b2ChainId) -> i32 { hit(2850); 1 }
unsafe extern "C" fn s2851(_a0: S_b2JointId, _a1: i32) { hit(2851);  }
unsafe extern "C" fn s2852(_a0: S_b2JointId) -> i32 { hit(2852); 1 }
unsafe extern "C" fn s2853(_a0: S_b2JointId) -> i64 { hit(2853); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2854(_a0: S_b2JointId) -> S_b2BodyId { hit(2854); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2855(_a0: S_b2JointId) -> S_b2BodyId { hit(2855); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2856(_a0: S_b2JointId) -> S_b2WorldId { hit(2856); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2857(_a0: S_b2JointId, _a1: usize) { hit(2857);  }
unsafe extern "C" fn s2858(_a0: S_b2JointId) -> S_b2Transform { hit(2858); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2859(_a0: S_b2JointId, _a1: usize) { hit(2859);  }
unsafe extern "C" fn s2860(_a0: S_b2JointId) -> S_b2Transform { hit(2860); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2861(_a0: S_b2JointId, _a1: i32) { hit(2861);  }
unsafe extern "C" fn s2862(_a0: S_b2JointId) -> i32 { hit(2862); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2863(_a0: S_b2JointId, _a1: usize) { hit(2863);  }
unsafe extern "C" fn s2864(_a0: S_b2JointId) -> usize { hit(2864); crate::trace::object(2864) }
unsafe extern "C" fn s2865(_a0: S_b2JointId) { hit(2865);  }
unsafe extern "C" fn s2866(_a0: S_b2JointId) -> S_b2Vec2 { hit(2866); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2867(_a0: S_b2JointId) -> f32 { hit(2867); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2868(_a0: S_b2JointId) -> f32 { hit(2868); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2869(_a0: S_b2JointId) -> f32 { hit(2869); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2870(_a0: S_b2JointId, _a1: f32, _a2: f32) { hit(2870);  }
unsafe extern "C" fn s2871(_a0: S_b2JointId, _a1: usize, _a2: usize) { hit(2871);  }
unsafe extern "C" fn s2872(_a0: S_b2JointId, _a1: f32) { hit(2872);  }
unsafe extern "C" fn s2873(_a0: S_b2JointId) -> f32 { hit(2873); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2874(_a0: S_b2JointId, _a1: f32) { hit(2874);  }
unsafe extern "C" fn s2875(_a0: S_b2JointId) -> f32 { hit(2875); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2876(_a0: S_b2JointId, _a1: f32) { hit(2876);  }
unsafe extern "C" fn s2877(_a0: S_b2JointId) -> f32 { hit(2877); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2878(_a0: S_b2JointId, _a1: i32) { hit(2878);  }
unsafe extern "C" fn s2879(_a0: S_b2JointId) -> i32 { hit(2879); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2880(_a0: S_b2JointId, _a1: f32, _a2: f32) { hit(2880);  }
unsafe extern "C" fn s2881(_a0: S_b2JointId, _a1: usize, _a2: usize) { hit(2881);  }
unsafe extern "C" fn s2882(_a0: S_b2JointId, _a1: f32) { hit(2882);  }
unsafe extern "C" fn s2883(_a0: S_b2JointId, _a1: f32) { hit(2883);  }
unsafe extern "C" fn s2884(_a0: S_b2JointId) -> f32 { hit(2884); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2885(_a0: S_b2JointId) -> f32 { hit(2885); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2886(_a0: S_b2JointId, _a1: i32) { hit(2886);  }
unsafe extern "C" fn s2887(_a0: S_b2JointId) -> i32 { hit(2887); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2888(_a0: S_b2JointId, _a1: f32, _a2: f32) { hit(2888);  }
unsafe extern "C" fn s2889(_a0: S_b2JointId) -> f32 { hit(2889); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2890(_a0: S_b2JointId) -> f32 { hit(2890); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2891(_a0: S_b2JointId) -> f32 { hit(2891); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2892(_a0: S_b2JointId, _a1: i32) { hit(2892);  }
unsafe extern "C" fn s2893(_a0: S_b2JointId) -> i32 { hit(2893); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2894(_a0: S_b2JointId, _a1: f32) { hit(2894);  }
unsafe extern "C" fn s2895(_a0: S_b2JointId) -> f32 { hit(2895); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2896(_a0: S_b2JointId, _a1: f32) { hit(2896);  }
unsafe extern "C" fn s2897(_a0: S_b2JointId) -> f32 { hit(2897); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2898(_a0: S_b2JointId) -> f32 { hit(2898); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2899(_a0: S_b2JointId, _a1: usize) { hit(2899);  }
unsafe extern "C" fn s2900(_a0: S_b2JointId) -> S_b2Vec2 { hit(2900); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2901(_a0: S_b2JointId, _a1: f32) { hit(2901);  }
unsafe extern "C" fn s2902(_a0: S_b2JointId) -> f32 { hit(2902); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2903(_a0: S_b2JointId, _a1: f32) { hit(2903);  }
unsafe extern "C" fn s2904(_a0: S_b2JointId) -> f32 { hit(2904); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2905(_a0: S_b2JointId, _a1: f32) { hit(2905);  }
unsafe extern "C" fn s2906(_a0: S_b2JointId) -> f32 { hit(2906); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2907(_a0: S_b2JointId, _a1: f32) { hit(2907);  }
unsafe extern "C" fn s2908(_a0: S_b2JointId) -> f32 { hit(2908); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2909(_a0: S_b2JointId, _a1: f32) { hit(2909);  }
unsafe extern "C" fn s2910(_a0: S_b2JointId) -> f32 { hit(2910); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2911(_a0: S_b2JointId, _a1: f32) { hit(2911);  }
unsafe extern "C" fn s2912(_a0: S_b2JointId) -> f32 { hit(2912); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2913(_a0: S_b2JointId, _a1: f32) { hit(2913);  }
unsafe extern "C" fn s2914(_a0: S_b2JointId) -> f32 { hit(2914); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2915(_a0: S_b2JointId, _a1: f32) { hit(2915);  }
unsafe extern "C" fn s2916(_a0: S_b2JointId) -> f32 { hit(2916); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2917(_a0: S_b2JointId, _a1: f32) { hit(2917);  }
unsafe extern "C" fn s2918(_a0: S_b2JointId) -> f32 { hit(2918); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2919(_a0: S_b2JointId, _a1: i32) { hit(2919);  }
unsafe extern "C" fn s2920(_a0: S_b2JointId) -> i32 { hit(2920); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2921(_a0: S_b2JointId, _a1: f32) { hit(2921);  }
unsafe extern "C" fn s2922(_a0: S_b2JointId) -> f32 { hit(2922); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2923(_a0: S_b2JointId, _a1: f32) { hit(2923);  }
unsafe extern "C" fn s2924(_a0: S_b2JointId) -> f32 { hit(2924); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2925(_a0: S_b2JointId, _a1: f32) { hit(2925);  }
unsafe extern "C" fn s2926(_a0: S_b2JointId) -> f32 { hit(2926); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2927(_a0: S_b2JointId, _a1: i32) { hit(2927);  }
unsafe extern "C" fn s2928(_a0: S_b2JointId) -> i32 { hit(2928); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2929(_a0: S_b2JointId) -> f32 { hit(2929); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2930(_a0: S_b2JointId) -> f32 { hit(2930); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2931(_a0: S_b2JointId, _a1: f32, _a2: f32) { hit(2931);  }
unsafe extern "C" fn s2932(_a0: S_b2JointId, _a1: i32) { hit(2932);  }
unsafe extern "C" fn s2933(_a0: S_b2JointId) -> i32 { hit(2933); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2934(_a0: S_b2JointId, _a1: f32) { hit(2934);  }
unsafe extern "C" fn s2935(_a0: S_b2JointId) -> f32 { hit(2935); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2936(_a0: S_b2JointId, _a1: f32) { hit(2936);  }
unsafe extern "C" fn s2937(_a0: S_b2JointId) -> f32 { hit(2937); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2938(_a0: S_b2JointId) -> f32 { hit(2938); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2939(_a0: S_b2JointId) -> f32 { hit(2939); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2940(_a0: S_b2JointId) -> f32 { hit(2940); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2941(_a0: S_b2JointId, _a1: i32) { hit(2941);  }
unsafe extern "C" fn s2942(_a0: S_b2JointId) -> i32 { hit(2942); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2943(_a0: S_b2JointId, _a1: f32) { hit(2943);  }
unsafe extern "C" fn s2944(_a0: S_b2JointId) -> f32 { hit(2944); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2945(_a0: S_b2JointId, _a1: f32) { hit(2945);  }
unsafe extern "C" fn s2946(_a0: S_b2JointId) -> f32 { hit(2946); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2947(_a0: S_b2JointId, _a1: f32) { hit(2947);  }
unsafe extern "C" fn s2948(_a0: S_b2JointId) -> f32 { hit(2948); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2949(_a0: S_b2JointId) -> f32 { hit(2949); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2950(_a0: S_b2JointId, _a1: i32) { hit(2950);  }
unsafe extern "C" fn s2951(_a0: S_b2JointId) -> i32 { hit(2951); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2952(_a0: S_b2JointId) -> f32 { hit(2952); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2953(_a0: S_b2JointId) -> f32 { hit(2953); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2954(_a0: S_b2JointId, _a1: f32, _a2: f32) { hit(2954);  }
unsafe extern "C" fn s2955(_a0: S_b2JointId, _a1: i32) { hit(2955);  }
unsafe extern "C" fn s2956(_a0: S_b2JointId) -> i32 { hit(2956); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2957(_a0: S_b2JointId, _a1: f32) { hit(2957);  }
unsafe extern "C" fn s2958(_a0: S_b2JointId) -> f32 { hit(2958); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2959(_a0: S_b2JointId) -> f32 { hit(2959); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2960(_a0: S_b2JointId, _a1: f32) { hit(2960);  }
unsafe extern "C" fn s2961(_a0: S_b2JointId) -> f32 { hit(2961); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2962(_a0: S_b2JointId, _a1: f32) { hit(2962);  }
unsafe extern "C" fn s2963(_a0: S_b2JointId) -> f32 { hit(2963); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2964(_a0: S_b2JointId, _a1: f32) { hit(2964);  }
unsafe extern "C" fn s2965(_a0: S_b2JointId) -> f32 { hit(2965); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2966(_a0: S_b2JointId, _a1: f32) { hit(2966);  }
unsafe extern "C" fn s2967(_a0: S_b2JointId) -> f32 { hit(2967); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2968(_a0: S_b2JointId, _a1: f32) { hit(2968);  }
unsafe extern "C" fn s2969(_a0: S_b2JointId) -> f32 { hit(2969); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2970(_a0: S_b2JointId, _a1: i32) { hit(2970);  }
unsafe extern "C" fn s2971(_a0: S_b2JointId) -> i32 { hit(2971); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2972(_a0: S_b2JointId, _a1: f32) { hit(2972);  }
unsafe extern "C" fn s2973(_a0: S_b2JointId) -> f32 { hit(2973); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2974(_a0: S_b2JointId, _a1: f32) { hit(2974);  }
unsafe extern "C" fn s2975(_a0: S_b2JointId) -> f32 { hit(2975); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2976(_a0: S_b2JointId, _a1: i32) { hit(2976);  }
unsafe extern "C" fn s2977(_a0: S_b2JointId) -> i32 { hit(2977); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2978(_a0: S_b2JointId) -> f32 { hit(2978); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2979(_a0: S_b2JointId) -> f32 { hit(2979); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2980(_a0: S_b2JointId, _a1: f32, _a2: f32) { hit(2980);  }
unsafe extern "C" fn s2981(_a0: S_b2JointId, _a1: i32) { hit(2981);  }
unsafe extern "C" fn s2982(_a0: S_b2JointId) -> i32 { hit(2982); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2983(_a0: S_b2JointId, _a1: f32) { hit(2983);  }
unsafe extern "C" fn s2984(_a0: S_b2JointId) -> f32 { hit(2984); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2985(_a0: S_b2JointId, _a1: f32) { hit(2985);  }
unsafe extern "C" fn s2986(_a0: S_b2JointId) -> f32 { hit(2986); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2987(_a0: S_b2JointId) -> f32 { hit(2987); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2988(_a0: S_b2ContactId) -> i32 { hit(2988); 1 }
unsafe extern "C" fn s2989(_a0: S_b2ContactId) -> S_b2ContactData { hit(2989); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2990() -> S_b2WorldDef { hit(2990); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2991() -> S_b2BodyDef { hit(2991); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2992() -> S_b2ShapeDef { hit(2992); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2993() -> S_b2ChainDef { hit(2993); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2994() -> S_b2DistanceJointDef { hit(2994); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2995() -> S_b2MotorJointDef { hit(2995); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2996() -> S_b2FilterJointDef { hit(2996); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2997() -> S_b2PrismaticJointDef { hit(2997); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2998() -> S_b2RevoluteJointDef { hit(2998); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s2999() -> S_b2WeldJointDef { hit(2999); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3000() -> S_b2WheelJointDef { hit(3000); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3001() -> S_b2ExplosionDef { hit(3001); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3002() -> S_b2Filter { hit(3002); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3003() -> S_b2QueryFilter { hit(3003); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3004() -> S_b2SurfaceMaterial { hit(3004); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3005(_a0: f32, _a1: f32) -> S_b2Polygon { hit(3005); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3006(_a0: f32, _a1: f32, _a2: usize, _a3: usize) -> S_b2Polygon { hit(3006); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3007(_a0: usize, _a1: i32) -> S_b2Hull { hit(3007); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3008(_a0: usize, _a1: f32) -> S_b2Polygon { hit(3008); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3009(_a0: usize, _a1: usize, _a2: usize) -> S_b2Polygon { hit(3009); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3010(_a0: usize) { hit(3010); unsafe { crate::impls::glblntrpMmry_Free(_a0) } }
unsafe extern "C" fn s3011(_a0: u64) -> usize { hit(3011); unsafe { crate::impls::glblntrpMmry_Alloc(_a0) } }
unsafe extern "C" fn s3012() { hit(3012);  }
unsafe extern "C" fn s3013(_a0: i32, _a1: i32) -> i64 { hit(3013); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3014() -> i64 { hit(3014); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3015(_a0: u32) -> i64 { hit(3015); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3016(_a0: u32) -> i64 { hit(3016); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3017(_a0: usize, _a1: i64) -> i64 { hit(3017); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3018(_a0: usize, _a1: i64, _a2: i32, _a3: i32) -> i64 { hit(3018); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3019(_a0: u32, _a1: i64, _a2: i32, _a3: i32) -> i64 { hit(3019); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3020(_a0: u32, _a1: usize, _a2: i32, _a3: i64, _a4: usize) -> i64 { hit(3020); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3021(_a0: u64) { hit(3021); unsafe { crate::impls::globalSdl_DelayPrecise(_a0) } }
unsafe extern "C" fn s3022() -> i32 { hit(3022); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3023(_a0: usize) -> i32 { hit(3023); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3024(_a0: usize, _a1: S_Sandbox_InteropData) -> i32 { hit(3024); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3025(_a0: usize, _a1: usize) -> usize { hit(3025); crate::trace::object(3025) }
unsafe extern "C" fn s3026(_a0: usize) -> i32 { hit(3026); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3027() -> S_Sandbox_InteropData { hit(3027); crate::trace::text(0) }
unsafe extern "C" fn s3028(_a0: usize) { hit(3028); unsafe { crate::impls::globalSdl_Free(_a0) } }
unsafe extern "C" fn s3029() -> S_Sandbox_InteropData { hit(3029); crate::trace::text(unsafe { crate::impls::globalSdl_GetError() }) }
unsafe extern "C" fn s3030(_a0: usize) -> usize { hit(3030); unsafe { crate::impls::globalSdl_GetDisplays(_a0) } }
unsafe extern "C" fn s3031() -> u32 { hit(3031); unsafe { crate::impls::globalSdl_GetPrimaryDisplay() } }
unsafe extern "C" fn s3032(_a0: usize) -> u32 { hit(3032); unsafe { crate::impls::globalSdl_GetDisplayForPoint(_a0) } }
unsafe extern "C" fn s3033(_a0: u32) -> f32 { hit(3033); unsafe { crate::impls::globalSdl_GetDisplayContentScale(_a0) } }
unsafe extern "C" fn s3034(_a0: u32, _a1: usize) -> i32 { hit(3034); unsafe { crate::impls::globalSdl_GetDisplayBounds(_a0, _a1) } }
unsafe extern "C" fn s3035(_a0: u32, _a1: usize) -> i32 { hit(3035); unsafe { crate::impls::globalSdl_GetDisplayUsableBounds(_a0, _a1) } }
unsafe extern "C" fn s3036(_a0: u32) -> usize { hit(3036); unsafe { crate::impls::globalSdl_GetDesktopDisplayMode(_a0) } }
unsafe extern "C" fn s3037(_a0: u32) -> usize { hit(3037); unsafe { crate::impls::globalSdl_GetCurrentDisplayMode(_a0) } }
unsafe extern "C" fn s3038(_a0: u32, _a1: usize) -> usize { hit(3038); crate::trace::object(3038) }
unsafe extern "C" fn s3039(_a0: u32, _a1: i32, _a2: i32, _a3: f32, _a4: i32, _a5: usize) -> i32 { hit(3039); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3040() -> S_Sandbox_InteropData { hit(3040); crate::trace::text(unsafe { crate::impls::globalSdl_GetCurrentVideoDriver() }) }
unsafe extern "C" fn s3041() -> u32 { hit(3041); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3042(_a0: u32) { hit(3042);  }
unsafe extern "C" fn s3043(_a0: usize) -> u32 { hit(3043); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3044(_a0: u32, _a1: usize, _a2: usize) -> usize { hit(3044); crate::trace::object(3044) }
unsafe extern "C" fn s3045(_a0: u32, _a1: usize, _a2: usize) -> i32 { hit(3045); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3046(_a0: u32, _a1: usize, _a2: i64) -> i32 { hit(3046); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3047(_a0: u32, _a1: usize, _a2: i32) -> i32 { hit(3047); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3048(_a0: u32, _a1: usize, _a2: i32) -> i32 { hit(3048); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3049(_a0: u32) -> usize { hit(3049); crate::trace::object(3049) }
unsafe extern "C" fn s3050(_a0: usize) -> u32 { hit(3050); unsafe { crate::impls::globalSdl_GetDisplayForWindow(_a0) } }
unsafe extern "C" fn s3051(_a0: usize, _a1: usize) -> i32 { hit(3051); unsafe { crate::impls::globalSdl_SetWindowFullscreenMode(_a0, _a1) } }
unsafe extern "C" fn s3052(_a0: usize, _a1: i32, _a2: i32, _a3: i64) -> usize { hit(3052); unsafe { crate::impls::globalSdl_CreateWindow(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s3053(_a0: usize, _a1: i32, _a2: i32, _a3: i64) -> usize { hit(3053); unsafe { crate::impls::globalSdl_CreateStartupWindow(_a0, _a1, _a2, _a3) } }
unsafe extern "C" fn s3054(_a0: usize) { hit(3054); unsafe { crate::impls::globalSdl_DestroyWindow(_a0) } }
unsafe extern "C" fn s3055(_a0: usize, _a1: usize) -> i32 { hit(3055); unsafe { crate::impls::globalSdl_SetHint(_a0, _a1) } }
unsafe extern "C" fn s3056(_a0: usize, _a1: usize, _a2: usize) -> i32 { hit(3056); unsafe { crate::impls::globalSdl_GetWindowPosition(_a0, _a1, _a2) } }
unsafe extern "C" fn s3057(_a0: usize, _a1: usize) -> i32 { hit(3057); unsafe { crate::impls::globalSdl_SetWindowTitle(_a0, _a1) } }
unsafe extern "C" fn s3058(_a0: usize) -> i32 { hit(3058); unsafe { crate::impls::globalSdl_ShowWindow(_a0) } }
unsafe extern "C" fn s3059(_a0: usize) -> i32 { hit(3059); unsafe { crate::impls::globalSdl_HideWindow(_a0) } }
unsafe extern "C" fn s3060(_a0: usize) -> i32 { hit(3060); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3061(_a0: usize) -> i32 { hit(3061); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3062(_a0: usize) -> i32 { hit(3062); unsafe { crate::impls::globalSdl_RestoreWindow(_a0) } }
unsafe extern "C" fn s3063(_a0: usize) -> i32 { hit(3063); unsafe { crate::impls::globalSdl_RaiseWindow(_a0) } }
unsafe extern "C" fn s3064(_a0: usize, _a1: usize, _a2: usize) -> i32 { hit(3064); unsafe { crate::impls::globalSdl_GetWindowSize(_a0, _a1, _a2) } }
unsafe extern "C" fn s3065(_a0: usize) -> f32 { hit(3065); unsafe { crate::impls::globalSdl_GetWindowPixelDensity(_a0) } }
unsafe extern "C" fn s3066(_a0: usize, _a1: i32, _a2: i32) -> i32 { hit(3066); unsafe { crate::impls::globalSdl_SetWindowMinimumSize(_a0, _a1, _a2) } }
unsafe extern "C" fn s3067(_a0: usize, _a1: i32, _a2: i32) -> i32 { hit(3067); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3068(_a0: usize, _a1: i32) -> i32 { hit(3068); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3069(_a0: usize, _a1: f32) -> i32 { hit(3069); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3070(_a0: usize, _a1: f32, _a2: f32) -> i32 { hit(3070); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3071(_a0: usize, _a1: usize) -> i32 { hit(3071); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3072(_a0: usize, _a1: i32) -> i32 { hit(3072); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3073(_a0: usize, _a1: i64) -> i32 { hit(3073); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3074(_a0: usize, _a1: i64) -> i32 { hit(3074); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3075(_a0: usize, _a1: f32) -> i32 { hit(3075); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3076(_a0: usize, _a1: i32, _a2: i32) -> i32 { hit(3076); unsafe { crate::impls::globalSdl_SetWindowSize(_a0, _a1, _a2) } }
unsafe extern "C" fn s3077(_a0: usize, _a1: usize, _a2: usize) -> i32 { hit(3077); unsafe { crate::impls::globalSdl_GetWindowSizeInPixels(_a0, _a1, _a2) } }
unsafe extern "C" fn s3078(_a0: usize) -> i64 { hit(3078); unsafe { crate::impls::globalSdl_GetWindowFlags(_a0) } }
unsafe extern "C" fn s3079(_a0: usize) -> f32 { hit(3079); unsafe { crate::impls::globalSdl_GetWindowDisplayScale(_a0) } }
unsafe extern "C" fn s3080(_a0: usize, _a1: i32, _a2: i32) -> i32 { hit(3080); unsafe { crate::impls::globalSdl_SetWindowPosition(_a0, _a1, _a2) } }
unsafe extern "C" fn s3081(_a0: usize, _a1: i32) -> i32 { hit(3081); unsafe { crate::impls::globalSdl_SetWindowBordered(_a0, _a1) } }
unsafe extern "C" fn s3082(_a0: usize, _a1: i32) -> i32 { hit(3082); unsafe { crate::impls::globalSdl_SetWindowResizable(_a0, _a1) } }
unsafe extern "C" fn s3083(_a0: usize, _a1: i32) -> i32 { hit(3083); unsafe { crate::impls::globalSdl_SetWindowFullscreen(_a0, _a1) } }
unsafe extern "C" fn s3084(_a0: usize) -> i32 { hit(3084); unsafe { crate::impls::globalSdl_SyncWindow(_a0) } }
unsafe extern "C" fn s3085(_a0: usize, _a1: i32, _a2: i32, _a3: i32, _a4: i32, _a5: i64) -> usize { hit(3085); crate::trace::object(3085) }
unsafe extern "C" fn s3086(_a0: i64) -> i32 { hit(3086); unsafe { crate::impls::globalSdl_InitSubSystem(_a0) } }
unsafe extern "C" fn s3087(_a0: i64) { hit(3087);  }
unsafe extern "C" fn s3088(_a0: usize) -> i32 { hit(3088); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3089(_a0: i32) { hit(3089);  }
unsafe extern "C" fn s3090(_a0: i32) { hit(3090);  }
unsafe extern "C" fn s3091() -> i32 { hit(3091); unsafe { crate::impls::globalSdl_DisableScreenSaver() } }
unsafe extern "C" fn s3092() -> i32 { hit(3092); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3093(_a0: i64) -> usize { hit(3093); unsafe { crate::impls::globalSdl_CreateSystemCursor(_a0) } }
unsafe extern "C" fn s3094(_a0: usize, _a1: i32, _a2: i32) -> usize { hit(3094); crate::trace::object(3094) }
unsafe extern "C" fn s3095(_a0: usize) { hit(3095);  }
unsafe extern "C" fn s3096(_a0: usize) -> i32 { hit(3096); unsafe { crate::impls::globalSdl_SetCursor(_a0) } }
unsafe extern "C" fn s3097() -> i32 { hit(3097); unsafe { crate::impls::globalSdl_ShowCursor() } }
unsafe extern "C" fn s3098() -> i32 { hit(3098); unsafe { crate::impls::globalSdl_HideCursor() } }
unsafe extern "C" fn s3099(_a0: u32) -> usize { hit(3099); crate::trace::object(3099) }
unsafe extern "C" fn s3100(_a0: u32) -> usize { hit(3100); crate::trace::object(3100) }
unsafe extern "C" fn s3101(_a0: usize) { hit(3101);  }
unsafe extern "C" fn s3102(_a0: usize, _a1: i64, _a2: i32) -> i32 { hit(3102); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3103(_a0: usize) -> S_Sandbox_InteropData { hit(3103); crate::trace::text(0) }
unsafe extern "C" fn s3104(_a0: usize) -> i64 { hit(3104); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3105(_a0: usize, _a1: u8, _a2: u8, _a3: u8) -> i32 { hit(3105); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3106(_a0: usize, _a1: u16, _a2: u16, _a3: u32) -> i32 { hit(3106); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3107(_a0: usize, _a1: u16, _a2: u16, _a3: u32) -> i32 { hit(3107); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3108(_a0: usize, _a1: i64) -> i32 { hit(3108); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3109(_a0: usize, _a1: i64, _a2: usize, _a3: i32) -> i32 { hit(3109); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3110(_a0: usize) -> i32 { hit(3110); unsafe { crate::impls::globalSdl_PollEvent(_a0) } }
unsafe extern "C" fn s3111(_a0: usize, _a1: usize) -> i32 { hit(3111); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3112(_a0: usize, _a1: usize) { hit(3112);  }
unsafe extern "C" fn s3113(_a0: usize) -> usize { hit(3113); unsafe { crate::impls::globalSdl_GetWindowFromEvent(_a0) } }
unsafe extern "C" fn s3114(_a0: usize, _a1: usize, _a2: usize) -> i32 { hit(3114); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3115(_a0: usize, _a1: usize) -> u32 { hit(3115); unsafe { crate::impls::globalSdl_GetMouseState(_a0, _a1) } }
unsafe extern "C" fn s3116(_a0: usize, _a1: usize) -> u32 { hit(3116); unsafe { crate::impls::globalSdl_GetGlobalMouseState(_a0, _a1) } }
unsafe extern "C" fn s3117(_a0: i32) -> i32 { hit(3117); unsafe { crate::impls::globalSdl_CaptureMouse(_a0) } }
unsafe extern "C" fn s3118() -> usize { hit(3118); unsafe { crate::impls::globalSdl_GetMouseFocus() } }
unsafe extern "C" fn s3119() -> usize { hit(3119); unsafe { crate::impls::globalSdl_GetKeyboardFocus() } }
unsafe extern "C" fn s3120(_a0: usize, _a1: i32) -> i32 { hit(3120); unsafe { crate::impls::globalSdl_SetWindowRelativeMouseMode(_a0, _a1) } }
unsafe extern "C" fn s3121(_a0: usize, _a1: f32, _a2: f32) { hit(3121); unsafe { crate::impls::globalSdl_WarpMouseInWindow(_a0, _a1, _a2) } }
unsafe extern "C" fn s3122() -> u32 { hit(3122); unsafe { crate::impls::globalSdl_GetModState() } }
unsafe extern "C" fn s3123(_a0: i32, _a1: u32, _a2: i32) -> u32 { hit(3123); unsafe { crate::impls::globalSdl_GetKeyFromScancode(_a0, _a1, _a2) } }
unsafe extern "C" fn s3124(_a0: u32) -> S_Sandbox_InteropData { hit(3124); crate::trace::text(unsafe { crate::impls::globalSdl_GetKeyName(_a0) }) }
unsafe extern "C" fn s3125(_a0: u32) { hit(3125);  }
unsafe extern "C" fn s3126(_a0: usize) -> i32 { hit(3126); unsafe { crate::impls::globalSdl_GetWindowRelativeMouseMode(_a0) } }
unsafe extern "C" fn s3127(_a0: usize) -> i32 { hit(3127); unsafe { crate::impls::globalSdl_StopTextInput(_a0) } }
unsafe extern "C" fn s3128(_a0: usize) -> i32 { hit(3128); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3129(_a0: usize, _a1: usize, _a2: i32) -> i32 { hit(3129); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3130(_a0: usize) -> i32 { hit(3130); unsafe { crate::impls::globalSdl_StartTextInput(_a0) } }
unsafe extern "C" fn s3131(_a0: i32, _a1: i32, _a2: u32, _a3: usize, _a4: i32) -> usize { hit(3131); crate::trace::object(3131) }
unsafe extern "C" fn s3132(_a0: usize) { hit(3132);  }
unsafe extern "C" fn s3133(_a0: usize, _a1: usize) -> i32 { hit(3133); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3134(_a0: usize) -> i32 { hit(3134); unsafe { crate::impls::globalSdl_WindowHasSurface(_a0) } }
unsafe extern "C" fn s3135(_a0: usize) -> i32 { hit(3135); unsafe { crate::impls::globalSdl_DestroyWindowSurface(_a0) } }
unsafe extern "C" fn s3136(_a0: usize, _a1: u8, _a2: u8, _a3: u8, _a4: u8) -> i32 { hit(3136); unsafe { crate::impls::globalSdl_FillWindowColor(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s3137(_a0: usize, _a1: i32, _a2: i32, _a3: usize, _a4: i32) -> i32 { hit(3137); unsafe { crate::impls::globalSdl_PresentWindowPixels(_a0, _a1, _a2, _a3, _a4) } }
unsafe extern "C" fn s3138(_a0: usize, _a1: usize, _a2: usize, _a3: usize) { hit(3138);  }
unsafe extern "C" fn s3139(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: i32, _a5: usize, _a6: i32) { hit(3139);  }
unsafe extern "C" fn s3140(_a0: usize, _a1: usize, _a2: usize, _a3: usize, _a4: i32, _a5: usize) { hit(3140);  }
unsafe extern "C" fn s3141(_a0: usize) -> S_Sandbox_InteropData { hit(3141); crate::trace::text(0) }
unsafe extern "C" fn s3142(_a0: usize, _a1: usize) -> i32 { hit(3142); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3143(_a0: usize, _a1: usize, _a2: usize) -> i32 { hit(3143); unsafe { core::mem::zeroed() } }
unsafe extern "C" fn s3144(_a0: usize, _a1: i32) { hit(3144);  }
unsafe extern "C" fn s3145(_a0: usize, _a1: i32) { hit(3145);  }
unsafe extern "C" fn s3146(_a0: usize, _a1: i32) { hit(3146);  }
unsafe extern "C" fn s3147(_a0: usize, _a1: i32) { hit(3147);  }
unsafe extern "C" fn s3148(_a0: usize) { hit(3148);  }
unsafe extern "C" fn s3149(_a0: usize) { hit(3149);  }
unsafe extern "C" fn s3150(_a0: usize, _a1: i32) { hit(3150);  }
unsafe extern "C" fn s3151(_a0: usize, _a1: i32) { hit(3151);  }
unsafe extern "C" fn s3152(_a0: usize, _a1: i32, _a2: i32, _a3: usize, _a4: usize) { hit(3152);  }

pub static NAMES: [&str; 3153] = [
    "Debug_Error",
    "AudioDecoder_Open",
    "AudioDecoder_Seek",
    "AudioDecoder_Read",
    "AudioDecoder_Dispose",
    "AudioNative_Initialize",
    "AudioNative_Shutdown",
    "AudioNative_Open",
    "AudioNative_Close",
    "AudioNative_Resume",
    "AudioNative_QueuedFrames",
    "AudioNative_Submit",
    "AudioNative_ClearBuffer",
    "AudioNative_GetDevices",
    "AudioNative_FreeDevices",
    "AudioNative_DeviceName",
    "AudioNative_PlaySoundAtOSLevel",
    "AudioRead_Begin",
    "AudioRead_IsComplete",
    "AudioRead_Size",
    "AudioRead_CopyTo",
    "AudioRead_Dispose",
    "From_AnimationGraphNodeDefinition_To_GraphAimIKNode",
    "To_AnimationGraphNodeDefinition_From_GraphAimIKNode",
    "CAimIKNode_Definition_Add",
    "Get__CAimIKNode_Definition_m_childNodeIdx",
    "Set__CAimIKNode_Definition_m_childNodeIdx",
    "Get__CAimIKNode_Definition_m_targetNodeIdx",
    "Set__CAimIKNode_Definition_m_targetNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphAndNode",
    "To_AnimationGraphNodeDefinition_From_GraphAndNode",
    "CAndNode_Definition_Add",
    "CAndNode_Definition_GetConditionNodeIndices",
    "CAnimClipBuilder_Create",
    "CAnimClipBuilder_DeleteThis",
    "CAnimClipBuilder_AddSecondaryAnimation",
    "CAnimClipBuilder_AddFrame",
    "CAnimClipBuilder_AddFloatChannelTrack",
    "CAnimClipBuilder_AddSyncEvent",
    "CAnimClipBuilder_AddManagedEvent",
    "CAnimClipBuilder_CreateResource",
    "CnmClpRsrc_DestroyStrongHandle",
    "CnmClpRsrc_IsStrongHandleValid",
    "CnmClpRsrc_IsError",
    "CnmClpRsrc_IsStrongHandleLoaded",
    "CnmClpRsrc_CopyStrongHandle",
    "CnmClpRsrc_GetBindingPtr",
    "CnmClpRsrc_GetGuid",
    "CnmClpRsrc_GetNumFrames",
    "CnmClpRsrc_GetDuration",
    "CnmClpRsrc_GetFPS",
    "CnmClpRsrc_IsAdditive",
    "CnmClpRsrc_GetNumTracks",
    "CnmClpRsrc_GetNumSyncEvents",
    "CnmClpRsrc_GetNumEvents",
    "CnmClpRsrc_GetEventName",
    "CnmClpRsrc_GetEventData",
    "CnmClpRsrc_GetSkeletonName",
    "CnmClpRsrc_GetSkeleton",
    "CnmClpRsrc_IsBound",
    "CnmClpRsrc_GetFloatChannelValue",
    "CnmClpRsrc_GetBoneParentSpaceTransformS2",
    "CnmClpRsrc_GetRootMotionTransformS2",
    "CnmClpRsrc_GetAverageLinearVelocity",
    "CnmGrph2Cntrllr_GetControlParameterIndex",
    "CnmGrph2Cntrllr_GetControlParameterType",
    "CnmGrph2Cntrllr_GetControlParameterIDHash",
    "CnmGrph2Cntrllr_SetParamFloat",
    "CnmGrph2Cntrllr_SetParamBool",
    "CnmGrph2Cntrllr_SetParamID",
    "CnmGrph2Cntrllr_SetParamVector",
    "CnmGrph2Cntrllr_SetParamTarget",
    "CnmGrph2Cntrllr_GetParamFloat",
    "CnmGrph2Cntrllr_GetParamBool",
    "CnmGrph2Cntrllr_GetParamVector",
    "CnmGrph2Cntrllr_GetParamTarget",
    "CnmGrph2Cntrllr_ResetControlParameters",
    "CnmGrph2Cntrllr_ResetControlParameter",
    "CnmGrph2Cntrllr_IsTagActive",
    "CnmGrph2Cntrllr_GetFloatChannelValue",
    "CnmGrph2Cntrllr_HasExternalGraphSlot",
    "CnmGrph2Cntrllr_IsExternalGraphSlotConnected",
    "CnmGrph2Cntrllr_ConnectExternalGraph",
    "CnmGrph2Cntrllr_DisconnectExternalGraph",
    "CnmGrph2Cntrllr_GetExternalGraphTiming",
    "CnmGrph2Cntrllr_IsGraphNodeActive",
    "CnmGrph2Cntrllr_GetNodeDebugInfo",
    "CnmGrph2Cntrllr_GetNodeDebugValue",
    "CnmGrph2Cntrllr_GetDebugIDName",
    "CnmGrph2Cntrllr_GetSyncTrackEvent",
    "CnmGrph2Cntrllr_GetStateMachineTransitionState",
    "CnmGrph2Cntrllr_GetSelectorState",
    "CnmGrph2Cntrllr_GetTransitionProgressPercentage",
    "CnmGrph2Cntrllr_GetParameterizedBlendDebugInfo",
    "CnmGrph2Cntrllr_GetBlend2DParameter",
    "CnmGrph2Cntrllr_GetLayerWeight",
    "CnmGrph2Cntrllr_GetIKWeight",
    "CnmGrph2Cntrllr_HasDebuggableGraphInstance",
    "CnmGrph2Cntrllr_StartRecording",
    "CnmGrph2Cntrllr_StopRecording",
    "CnmGrph2Cntrllr_ClearRecording",
    "CnmGrph2Cntrllr_IsRecording",
    "CnmGrph2Cntrllr_HasRecordedData",
    "CnmGrph2Cntrllr_StartRecordingPlayback",
    "CnmGrph2Cntrllr_StopRecordingPlayback",
    "CnmGrph2Cntrllr_IsRecordingPlaybackActive",
    "CnmGrph2Cntrllr_GoToRecordedUpdate",
    "CnmGrph2Cntrllr_GetNumRecordedUpdates",
    "CnmGrph2Cntrllr_GetCurrentRecordedUpdateIndex",
    "CnmGrph2Cntrllr_GetCurrentRecordedUpdateInfo",
    "CnmGrph2Cntrllr_GetRecordedUpdateInfo",
    "CnmGrph2Cntrllr_GetRecordedCharacterTransformS2",
    "CnmGrph2Cntrllr_TriggerParamBool",
    "CnmGrph2Cntrllr_IsParamBoolTriggerPending",
    "CnmGrph2Rsrc_DestroyStrongHandle",
    "CnmGrph2Rsrc_IsStrongHandleValid",
    "CnmGrph2Rsrc_IsError",
    "CnmGrph2Rsrc_IsStrongHandleLoaded",
    "CnmGrph2Rsrc_CopyStrongHandle",
    "CnmGrph2Rsrc_GetBindingPtr",
    "CnmGrph2Rsrc_GetGuid",
    "CnmGrph2Rsrc_GetNumAnimationSlots",
    "CnmGrph2Rsrc_GetAnimationSlotName",
    "CnmGrph2Rsrc_GetVariationID",
    "CnmGrph2Rsrc_GetModelName",
    "CnmGrph2Rsrc_GetNumParameters",
    "CnmGrph2Rsrc_GetParameterName",
    "CnmGrph2Rsrc_GetParameterType",
    "CnmGrph2Rsrc_GetParameterMin",
    "CnmGrph2Rsrc_GetParameterMax",
    "CnmGrph2Rsrc_GetParameterOptionCount",
    "CnmGrph2Rsrc_GetParameterOption",
    "CnmSkltnBldr_Create",
    "CnmSkltnBldr_DeleteThis",
    "CnmSkltnBldr_AddSecondarySkeleton",
    "CnmSkltnBldr_AddBone",
    "CnmSkltnBldr_AddFloatChannelSet",
    "CnmSkltnBldr_AddFloatChannel",
    "CnmSkltnBldr_AddBoneMask",
    "CnmSkltnBldr_CreateResource",
    "CnmSkltnRsrc_DestroyStrongHandle",
    "CnmSkltnRsrc_IsStrongHandleValid",
    "CnmSkltnRsrc_IsError",
    "CnmSkltnRsrc_IsStrongHandleLoaded",
    "CnmSkltnRsrc_CopyStrongHandle",
    "CnmSkltnRsrc_GetBindingPtr",
    "CnmSkltnRsrc_GetGuid",
    "CnmSkltnRsrc_GetNumBones",
    "CnmSkltnRsrc_HasFloatChannel",
    "CnmSkltnRsrc_GetLowLODBoneCount",
    "CnmSkltnRsrc_GetBoneName",
    "CnmSkltnRsrc_GetParentBoneIndex",
    "CnmSkltnRsrc_GetBoneParentSpaceTransformS2",
    "CnmSkltnRsrc_GetBoneModelSpaceTransformS2",
    "CnmSkltnRsrc_IsPropSkeleton",
    "CnmSkltnRsrc_HasSyntheticRootBone",
    "CnmSkltnRsrc_GetNumSecondarySkeletons",
    "CnmSkltnRsrc_GetSecondarySkeletonName",
    "CnmSkltnRsrc_GetNumMaskDefinitions",
    "CnmSkltnRsrc_GetMaskDefinitionName",
    "CnmtnGrpBldr_DeleteThis",
    "CnmtnGrpBldr_Create",
    "CnmtnGrpBldr_AddAnimation",
    "CnmtnGrpBldr_AddFrame",
    "CnmtnGrpBldr_SetName",
    "CnmtnGrpBldr_SetFrameRate",
    "CnmtnGrpBldr_SetLooping",
    "CnmtnGrpBldr_SetDelta",
    "CnmtnGrpBldr_SetDisableInterpolation",
    "From_AnimationGraphNodeDefinition_To_GraphAnimationPoseNode",
    "To_AnimationGraphNodeDefinition_From_GraphAnimationPoseNode",
    "CnmtnPsNd_Definition_Add",
    "CnmtnPsNd_Definition_GetInputTimeRemapRange",
    "Get__CnmtnPsNd_Definition_m_dataSlotIdx",
    "Set__CnmtnPsNd_Definition_m_dataSlotIdx",
    "Get__CnmtnPsNd_Definition_m_poseTimeValueNodeIdx",
    "Set__CnmtnPsNd_Definition_m_poseTimeValueNodeIdx",
    "Get__CnmtnPsNd_Definition_m_useFramesAsInput",
    "Set__CnmtnPsNd_Definition_m_useFramesAsInput",
    "Get__CnmtnPsNd_Definition_m_userSpecifiedTime",
    "Set__CnmtnPsNd_Definition_m_userSpecifiedTime",
    "CAttachment_GetInfluenceName",
    "CAttachment_GetInfluenceOffset",
    "CAttachment_GetInfluenceRotation",
    "Get__CAttachment_m_name",
    "Set__CAttachment_m_name",
    "Get__CAttachment_m_nInfluences",
    "Set__CAttachment_m_nInfluences",
    "Get__CAttachment_m_bIgnoreRotation",
    "Set__CAttachment_m_bIgnoreRotation",
    "CBinauralEffect_Create",
    "CBinauralEffect_Dispose",
    "CBinauralEffect_Apply",
    "From_AnimationGraphNodeDefinition_To_GraphBlend1DNode",
    "To_AnimationGraphNodeDefinition_From_GraphBlend1DNode",
    "CBlend1DNode_Definition_Add",
    "CBlend1DNode_Definition_GetBlendRanges",
    "CBlend1DNode_Definition_GetSourceNodeIndices",
    "Get__CBlend1DNode_Definition_m_allowLooping",
    "Set__CBlend1DNode_Definition_m_allowLooping",
    "Get__CBlend1DNode_Definition_m_parameterValueNodeIdx",
    "Set__CBlend1DNode_Definition_m_parameterValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphBlend2DNode",
    "To_AnimationGraphNodeDefinition_From_GraphBlend2DNode",
    "CBlend2DNode_Definition_Add",
    "CBlend2DNode_Definition_GetHullIndices",
    "CBlend2DNode_Definition_GetIndices",
    "CBlend2DNode_Definition_GetSourceNodeIndices",
    "CBlend2DNode_Definition_GetValues",
    "Get__CBlend2DNode_Definition_m_allowLooping",
    "Set__CBlend2DNode_Definition_m_allowLooping",
    "Get__CBlend2DNode_Definition_m_inputParameterNodeIdx0",
    "Set__CBlend2DNode_Definition_m_inputParameterNodeIdx0",
    "Get__CBlend2DNode_Definition_m_inputParameterNodeIdx1",
    "Set__CBlend2DNode_Definition_m_inputParameterNodeIdx1",
    "From_AnimationGraphNodeDefinition_To_GraphBoneMaskBlendNode",
    "To_AnimationGraphNodeDefinition_From_GraphBoneMaskBlendNode",
    "CBnMskBlndNd_Definition_Add",
    "Get__CBnMskBlndNd_Definition_m_blendWeightValueNodeIdx",
    "Set__CBnMskBlndNd_Definition_m_blendWeightValueNodeIdx",
    "Get__CBnMskBlndNd_Definition_m_sourceMaskNodeIdx",
    "Set__CBnMskBlndNd_Definition_m_sourceMaskNodeIdx",
    "Get__CBnMskBlndNd_Definition_m_targetMaskNodeIdx",
    "Set__CBnMskBlndNd_Definition_m_targetMaskNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphBoneMaskNode",
    "To_AnimationGraphNodeDefinition_From_GraphBoneMaskNode",
    "CBoneMaskNode_Definition_Add",
    "CBoneMaskNode_Definition_SetBoneMaskID",
    "From_AnimationGraphNodeDefinition_To_GraphBoneMaskSelectorNode",
    "To_AnimationGraphNodeDefinition_From_GraphBoneMaskSelectorNode",
    "CBnMskSlctrNd_Definition_Add",
    "CBnMskSlctrNd_Definition_GetMaskNodeIndices",
    "CBnMskSlctrNd_Definition_GetParameterValues",
    "Get__CBnMskSlctrNd_Definition_m_blendTime",
    "Set__CBnMskSlctrNd_Definition_m_blendTime",
    "Get__CBnMskSlctrNd_Definition_m_defaultMaskNodeIdx",
    "Set__CBnMskSlctrNd_Definition_m_defaultMaskNodeIdx",
    "Get__CBnMskSlctrNd_Definition_m_parameterValueNodeIdx",
    "Set__CBnMskSlctrNd_Definition_m_parameterValueNodeIdx",
    "Get__CBnMskSlctrNd_Definition_m_switchDynamically",
    "Set__CBnMskSlctrNd_Definition_m_switchDynamically",
    "From_AnimationGraphNodeDefinition_To_GraphBoneMaskSwitchNode",
    "To_AnimationGraphNodeDefinition_From_GraphBoneMaskSwitchNode",
    "CBnMskSwtchNd_Definition_Add",
    "Get__CBnMskSwtchNd_Definition_m_blendTime",
    "Set__CBnMskSwtchNd_Definition_m_blendTime",
    "Get__CBnMskSwtchNd_Definition_m_falseMaskNodeIdx",
    "Set__CBnMskSwtchNd_Definition_m_falseMaskNodeIdx",
    "Get__CBnMskSwtchNd_Definition_m_switchDynamically",
    "Set__CBnMskSwtchNd_Definition_m_switchDynamically",
    "Get__CBnMskSwtchNd_Definition_m_switchValueNodeIdx",
    "Set__CBnMskSwtchNd_Definition_m_switchValueNodeIdx",
    "Get__CBnMskSwtchNd_Definition_m_trueMaskNodeIdx",
    "Set__CBnMskSwtchNd_Definition_m_trueMaskNodeIdx",
    "CBuilderHitBox_SetBoneName",
    "CBuilderHitBox_SetSurface",
    "CBuilderHitBox_AddTag",
    "CBuilderHitBox_SetBox",
    "CBuilderHitBox_SetSphere",
    "CBuilderHitBox_SetCapsule",
    "CBuilderHitBox_SetHull",
    "CBldrMtrlGrp_SetName",
    "CBldrMtrlGrp_AddMaterial",
    "From_AnimationGraphNodeDefinition_To_GraphCachedBoolNode",
    "To_AnimationGraphNodeDefinition_From_GraphCachedBoolNode",
    "CCachedBoolNode_Definition_Add",
    "Get__CCachedBoolNode_Definition_m_cacheOnInit",
    "Set__CCachedBoolNode_Definition_m_cacheOnInit",
    "Get__CCachedBoolNode_Definition_m_sourceNodeIdx",
    "Set__CCachedBoolNode_Definition_m_sourceNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphCachedFloatNode",
    "To_AnimationGraphNodeDefinition_From_GraphCachedFloatNode",
    "CCachedFloatNode_Definition_Add",
    "Get__CCachedFloatNode_Definition_m_cacheOnInit",
    "Set__CCachedFloatNode_Definition_m_cacheOnInit",
    "Get__CCachedFloatNode_Definition_m_sourceNodeIdx",
    "Set__CCachedFloatNode_Definition_m_sourceNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphCachedIDNode",
    "To_AnimationGraphNodeDefinition_From_GraphCachedIDNode",
    "CCachedIDNode_Definition_Add",
    "Get__CCachedIDNode_Definition_m_cacheOnInit",
    "Set__CCachedIDNode_Definition_m_cacheOnInit",
    "Get__CCachedIDNode_Definition_m_sourceNodeIdx",
    "Set__CCachedIDNode_Definition_m_sourceNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphCachedTargetNode",
    "To_AnimationGraphNodeDefinition_From_GraphCachedTargetNode",
    "CCchdTrgtNd_Definition_Add",
    "Get__CCchdTrgtNd_Definition_m_cacheOnInit",
    "Set__CCchdTrgtNd_Definition_m_cacheOnInit",
    "Get__CCchdTrgtNd_Definition_m_sourceNodeIdx",
    "Set__CCchdTrgtNd_Definition_m_sourceNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphCachedVectorNode",
    "To_AnimationGraphNodeDefinition_From_GraphCachedVectorNode",
    "CCchdVctrNd_Definition_Add",
    "Get__CCchdVctrNd_Definition_m_cacheOnInit",
    "Set__CCchdVctrNd_Definition_m_cacheOnInit",
    "Get__CCchdVctrNd_Definition_m_sourceNodeIdx",
    "Set__CCchdVctrNd_Definition_m_sourceNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphClipNode",
    "To_AnimationGraphNodeDefinition_From_GraphClipNode",
    "CClipNode_Definition_Add",
    "CClipNode_Definition_GetGraphEvents",
    "Get__CClipNode_Definition_m_allowLooping",
    "Set__CClipNode_Definition_m_allowLooping",
    "Get__CClipNode_Definition_m_dataSlotIdx",
    "Set__CClipNode_Definition_m_dataSlotIdx",
    "Get__CClipNode_Definition_m_playInReverseValueNodeIdx",
    "Set__CClipNode_Definition_m_playInReverseValueNodeIdx",
    "Get__CClipNode_Definition_m_resetTimeValueNodeIdx",
    "Set__CClipNode_Definition_m_resetTimeValueNodeIdx",
    "Get__CClipNode_Definition_m_sampleRootMotion",
    "Set__CClipNode_Definition_m_sampleRootMotion",
    "Get__CClipNode_Definition_m_speedMultiplier",
    "Set__CClipNode_Definition_m_speedMultiplier",
    "Get__CClipNode_Definition_m_startSyncEventOffset",
    "Set__CClipNode_Definition_m_startSyncEventOffset",
    "From_AnimationGraphNodeDefinition_To_GraphClipSelectorNode",
    "To_AnimationGraphNodeDefinition_From_GraphClipSelectorNode",
    "CClpSlctrNd_Definition_Add",
    "CClpSlctrNd_Definition_GetConditionNodeIndices",
    "CClpSlctrNd_Definition_GetOptionNodeIndices",
    "From_AnimationGraphNodeDefinition_To_GraphConstBoolNode",
    "To_AnimationGraphNodeDefinition_From_GraphConstBoolNode",
    "CConstBoolNode_Definition_Add",
    "Get__CConstBoolNode_Definition_m_value",
    "Set__CConstBoolNode_Definition_m_value",
    "From_AnimationGraphNodeDefinition_To_GraphConstFloatNode",
    "To_AnimationGraphNodeDefinition_From_GraphConstFloatNode",
    "CConstFloatNode_Definition_Add",
    "Get__CConstFloatNode_Definition_m_value",
    "Set__CConstFloatNode_Definition_m_value",
    "From_AnimationGraphNodeDefinition_To_GraphConstIDNode",
    "To_AnimationGraphNodeDefinition_From_GraphConstIDNode",
    "CConstIDNode_Definition_Add",
    "CConstIDNode_Definition_SetValue",
    "From_AnimationGraphNodeDefinition_To_GraphConstTargetNode",
    "To_AnimationGraphNodeDefinition_From_GraphConstTargetNode",
    "CConstTargetNode_Definition_Add",
    "CConstTargetNode_Definition_SetBoneID",
    "Get__CConstTargetNode_Definition_m_isBoneTarget",
    "Set__CConstTargetNode_Definition_m_isBoneTarget",
    "Get__CConstTargetNode_Definition_m_isSet",
    "Set__CConstTargetNode_Definition_m_isSet",
    "Get__CConstTargetNode_Definition_m_rotation",
    "Set__CConstTargetNode_Definition_m_rotation",
    "Get__CConstTargetNode_Definition_m_translation",
    "Set__CConstTargetNode_Definition_m_translation",
    "From_AnimationGraphNodeDefinition_To_GraphConstVectorNode",
    "To_AnimationGraphNodeDefinition_From_GraphConstVectorNode",
    "CConstVectorNode_Definition_Add",
    "Get__CConstVectorNode_Definition_m_value",
    "Set__CConstVectorNode_Definition_m_value",
    "From_AnimationGraphNodeDefinition_To_GraphControlParameterBoolNode",
    "To_AnimationGraphNodeDefinition_From_GraphControlParameterBoolNode",
    "CCntrlPrmtrBlNd_Definition_Add",
    "Get__CCntrlPrmtrBlNd_Definition_m_defaultValue",
    "Set__CCntrlPrmtrBlNd_Definition_m_defaultValue",
    "From_AnimationGraphNodeDefinition_To_GraphControlParameterFloatNode",
    "To_AnimationGraphNodeDefinition_From_GraphControlParameterFloatNode",
    "CCntrlPrmtrFltNd_Definition_Add",
    "Get__CCntrlPrmtrFltNd_Definition_m_defaultValue",
    "Set__CCntrlPrmtrFltNd_Definition_m_defaultValue",
    "From_AnimationGraphNodeDefinition_To_GraphControlParameterIDNode",
    "To_AnimationGraphNodeDefinition_From_GraphControlParameterIDNode",
    "CCntrlPrmtrDNd_Definition_Add",
    "CCntrlPrmtrDNd_Definition_SetDefaultValue",
    "From_AnimationGraphNodeDefinition_To_GraphControlParameterTargetNode",
    "To_AnimationGraphNodeDefinition_From_GraphControlParameterTargetNode",
    "CCntrlPrmtrTrgtN_Definition_Add",
    "From_AnimationGraphNodeDefinition_To_GraphControlParameterVectorNode",
    "To_AnimationGraphNodeDefinition_From_GraphControlParameterVectorNode",
    "CCntrlPrmtrVctrN_Definition_Add",
    "Get__CCntrlPrmtrVctrN_Definition_m_defaultValue",
    "Set__CCntrlPrmtrVctrN_Definition_m_defaultValue",
    "From_AnimationGraphNodeDefinition_To_GraphCurrentSyncEventIDNode",
    "To_AnimationGraphNodeDefinition_From_GraphCurrentSyncEventIDNode",
    "CCrrntSyncvntDNd_Definition_Add",
    "Get__CCrrntSyncvntDNd_Definition_m_sourceStateNodeIdx",
    "Set__CCrrntSyncvntDNd_Definition_m_sourceStateNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphCurrentSyncEventNode",
    "To_AnimationGraphNodeDefinition_From_GraphCurrentSyncEventNode",
    "CCrrntSyncvntNd_Definition_Add",
    "CCrrntSyncvntNd_Definition_SetInfoType",
    "Get__CCrrntSyncvntNd_Definition_m_sourceStateNodeIdx",
    "Set__CCrrntSyncvntNd_Definition_m_sourceStateNodeIdx",
    "CDirectEffect_Create",
    "CDirectEffect_Dispose",
    "CDirectEffect_Apply",
    "From_AnimationGraphNodeDefinition_To_GraphDurationScaleNode",
    "To_AnimationGraphNodeDefinition_From_GraphDurationScaleNode",
    "CDrtnSclNd_Definition_Add",
    "Get__CDrtnSclNd_Definition_m_childNodeIdx",
    "Set__CDrtnSclNd_Definition_m_childNodeIdx",
    "Get__CDrtnSclNd_Definition_m_defaultInputValue",
    "Set__CDrtnSclNd_Definition_m_defaultInputValue",
    "Get__CDrtnSclNd_Definition_m_inputValueNodeIdx",
    "Set__CDrtnSclNd_Definition_m_inputValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphExternalPoseNode",
    "To_AnimationGraphNodeDefinition_From_GraphExternalPoseNode",
    "CxtrnlPsNd_Definition_Add",
    "From_AnimationGraphNodeDefinition_To_GraphFixedWeightBoneMaskNode",
    "To_AnimationGraphNodeDefinition_From_GraphFixedWeightBoneMaskNode",
    "CFxdWghtBnMskNd_Definition_Add",
    "Get__CFxdWghtBnMskNd_Definition_m_boneWeight",
    "Set__CFxdWghtBnMskNd_Definition_m_boneWeight",
    "From_AnimationGraphNodeDefinition_To_GraphFloatAngleMathNode",
    "To_AnimationGraphNodeDefinition_From_GraphFloatAngleMathNode",
    "CFltnglMthNd_Definition_Add",
    "CFltnglMthNd_Definition_SetOperation",
    "Get__CFltnglMthNd_Definition_m_inputValueNodeIdx",
    "Set__CFltnglMthNd_Definition_m_inputValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphFloatClampNode",
    "To_AnimationGraphNodeDefinition_From_GraphFloatClampNode",
    "CFloatClampNode_Definition_Add",
    "Get__CFloatClampNode_Definition_m_clampMax",
    "Set__CFloatClampNode_Definition_m_clampMax",
    "Get__CFloatClampNode_Definition_m_clampMin",
    "Set__CFloatClampNode_Definition_m_clampMin",
    "Get__CFloatClampNode_Definition_m_inputValueNodeIdx",
    "Set__CFloatClampNode_Definition_m_inputValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphFloatComparisonNode",
    "To_AnimationGraphNodeDefinition_From_GraphFloatComparisonNode",
    "CFltCmprsnNd_Definition_Add",
    "CFltCmprsnNd_Definition_SetComparison",
    "Get__CFltCmprsnNd_Definition_m_comparandValueNodeIdx",
    "Set__CFltCmprsnNd_Definition_m_comparandValueNodeIdx",
    "Get__CFltCmprsnNd_Definition_m_comparisonValue",
    "Set__CFltCmprsnNd_Definition_m_comparisonValue",
    "Get__CFltCmprsnNd_Definition_m_epsilon",
    "Set__CFltCmprsnNd_Definition_m_epsilon",
    "Get__CFltCmprsnNd_Definition_m_inputValueNodeIdx",
    "Set__CFltCmprsnNd_Definition_m_inputValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphFloatCurveEventNode",
    "To_AnimationGraphNodeDefinition_From_GraphFloatCurveEventNode",
    "CFltCrvvntNd_Definition_Add",
    "CFltCrvvntNd_Definition_SetMatchEventID",
    "CFltCrvvntNd_Definition_SetRules",
    "Get__CFltCrvvntNd_Definition_m_defaultValue",
    "Set__CFltCrvvntNd_Definition_m_defaultValue",
    "Get__CFltCrvvntNd_Definition_m_defaultValueNodeIdx",
    "Set__CFltCrvvntNd_Definition_m_defaultValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphFloatCurveNode",
    "To_AnimationGraphNodeDefinition_From_GraphFloatCurveNode",
    "CFloatCurveNode_Definition_Add",
    "CFloatCurveNode_Definition_GetCurve",
    "Get__CFloatCurveNode_Definition_m_inputValueNodeIdx",
    "Set__CFloatCurveNode_Definition_m_inputValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphFloatEaseNode",
    "To_AnimationGraphNodeDefinition_From_GraphFloatEaseNode",
    "CFloatEaseNode_Definition_Add",
    "CFloatEaseNode_Definition_SetEasingOp",
    "Get__CFloatEaseNode_Definition_m_easeTime",
    "Set__CFloatEaseNode_Definition_m_easeTime",
    "Get__CFloatEaseNode_Definition_m_inputValueNodeIdx",
    "Set__CFloatEaseNode_Definition_m_inputValueNodeIdx",
    "Get__CFloatEaseNode_Definition_m_startValue",
    "Set__CFloatEaseNode_Definition_m_startValue",
    "Get__CFloatEaseNode_Definition_m_useStartValue",
    "Set__CFloatEaseNode_Definition_m_useStartValue",
    "From_AnimationGraphNodeDefinition_To_GraphFloatMathNode",
    "To_AnimationGraphNodeDefinition_From_GraphFloatMathNode",
    "CFloatMathNode_Definition_Add",
    "CFloatMathNode_Definition_SetOperator",
    "Get__CFloatMathNode_Definition_m_inputValueNodeIdxA",
    "Set__CFloatMathNode_Definition_m_inputValueNodeIdxA",
    "Get__CFloatMathNode_Definition_m_inputValueNodeIdxB",
    "Set__CFloatMathNode_Definition_m_inputValueNodeIdxB",
    "Get__CFloatMathNode_Definition_m_returnAbsoluteResult",
    "Set__CFloatMathNode_Definition_m_returnAbsoluteResult",
    "Get__CFloatMathNode_Definition_m_returnNegatedResult",
    "Set__CFloatMathNode_Definition_m_returnNegatedResult",
    "Get__CFloatMathNode_Definition_m_valueB",
    "Set__CFloatMathNode_Definition_m_valueB",
    "From_AnimationGraphNodeDefinition_To_GraphFloatRandomNode",
    "To_AnimationGraphNodeDefinition_From_GraphFloatRandomNode",
    "CFloatRandomNode_Definition_Add",
    "Get__CFloatRandomNode_Definition_m_max",
    "Set__CFloatRandomNode_Definition_m_max",
    "Get__CFloatRandomNode_Definition_m_min",
    "Set__CFloatRandomNode_Definition_m_min",
    "From_AnimationGraphNodeDefinition_To_GraphFloatRangeComparisonNode",
    "To_AnimationGraphNodeDefinition_From_GraphFloatRangeComparisonNode",
    "CFltRngCmprsnNd_Definition_Add",
    "Get__CFltRngCmprsnNd_Definition_m_inputValueNodeIdx",
    "Set__CFltRngCmprsnNd_Definition_m_inputValueNodeIdx",
    "Get__CFltRngCmprsnNd_Definition_m_isInclusiveCheck",
    "Set__CFltRngCmprsnNd_Definition_m_isInclusiveCheck",
    "Get__CFltRngCmprsnNd_Definition_m_rangeMax",
    "Set__CFltRngCmprsnNd_Definition_m_rangeMax",
    "Get__CFltRngCmprsnNd_Definition_m_rangeMin",
    "Set__CFltRngCmprsnNd_Definition_m_rangeMin",
    "From_AnimationGraphNodeDefinition_To_GraphFloatRemapNode",
    "To_AnimationGraphNodeDefinition_From_GraphFloatRemapNode",
    "CFloatRemapNode_Definition_Add",
    "Get__CFloatRemapNode_Definition_m_inputRangeMax",
    "Set__CFloatRemapNode_Definition_m_inputRangeMax",
    "Get__CFloatRemapNode_Definition_m_inputRangeMin",
    "Set__CFloatRemapNode_Definition_m_inputRangeMin",
    "Get__CFloatRemapNode_Definition_m_inputValueNodeIdx",
    "Set__CFloatRemapNode_Definition_m_inputValueNodeIdx",
    "Get__CFloatRemapNode_Definition_m_outputRangeMax",
    "Set__CFloatRemapNode_Definition_m_outputRangeMax",
    "Get__CFloatRemapNode_Definition_m_outputRangeMin",
    "Set__CFloatRemapNode_Definition_m_outputRangeMin",
    "From_AnimationGraphNodeDefinition_To_GraphFloatSelectorNode",
    "To_AnimationGraphNodeDefinition_From_GraphFloatSelectorNode",
    "CFltSlctrNd_Definition_Add",
    "CFltSlctrNd_Definition_GetConditionNodeIndices",
    "CFltSlctrNd_Definition_SetEasingOp",
    "CFltSlctrNd_Definition_GetValues",
    "Get__CFltSlctrNd_Definition_m_defaultValue",
    "Set__CFltSlctrNd_Definition_m_defaultValue",
    "Get__CFltSlctrNd_Definition_m_easeTime",
    "Set__CFltSlctrNd_Definition_m_easeTime",
    "From_AnimationGraphNodeDefinition_To_GraphFloatSpringNode",
    "To_AnimationGraphNodeDefinition_From_GraphFloatSpringNode",
    "CFloatSpringNode_Definition_Add",
    "Get__CFloatSpringNode_Definition_m_dampingRatio",
    "Set__CFloatSpringNode_Definition_m_dampingRatio",
    "Get__CFloatSpringNode_Definition_m_hertz",
    "Set__CFloatSpringNode_Definition_m_hertz",
    "Get__CFloatSpringNode_Definition_m_inputValueNodeIdx",
    "Set__CFloatSpringNode_Definition_m_inputValueNodeIdx",
    "Get__CFloatSpringNode_Definition_m_startValue",
    "Set__CFloatSpringNode_Definition_m_startValue",
    "Get__CFloatSpringNode_Definition_m_useStartValue",
    "Set__CFloatSpringNode_Definition_m_useStartValue",
    "From_AnimationGraphNodeDefinition_To_GraphFloatSwitchNode",
    "To_AnimationGraphNodeDefinition_From_GraphFloatSwitchNode",
    "CFloatSwitchNode_Definition_Add",
    "Get__CFloatSwitchNode_Definition_m_falseValue",
    "Set__CFloatSwitchNode_Definition_m_falseValue",
    "Get__CFloatSwitchNode_Definition_m_falseValueNodeIdx",
    "Set__CFloatSwitchNode_Definition_m_falseValueNodeIdx",
    "Get__CFloatSwitchNode_Definition_m_switchValueNodeIdx",
    "Set__CFloatSwitchNode_Definition_m_switchValueNodeIdx",
    "Get__CFloatSwitchNode_Definition_m_trueValue",
    "Set__CFloatSwitchNode_Definition_m_trueValue",
    "Get__CFloatSwitchNode_Definition_m_trueValueNodeIdx",
    "Set__CFloatSwitchNode_Definition_m_trueValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphFootEventConditionNode",
    "To_AnimationGraphNodeDefinition_From_GraphFootEventConditionNode",
    "CFtvntCndtnNd_Definition_Add",
    "CFtvntCndtnNd_Definition_SetPhaseCondition",
    "CFtvntCndtnNd_Definition_SetRules",
    "Get__CFtvntCndtnNd_Definition_m_sourceStateNodeIdx",
    "Set__CFtvntCndtnNd_Definition_m_sourceStateNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphFootIKNode",
    "To_AnimationGraphNodeDefinition_From_GraphFootIKNode",
    "CFootIKNode_Definition_Add",
    "CFootIKNode_Definition_SetBlendMode",
    "CFootIKNode_Definition_SetLeftFootBoneID",
    "CFootIKNode_Definition_SetSwivelMode",
    "CFootIKNode_Definition_SetRightFootBoneID",
    "Get__CFootIKNode_Definition_m_blendTime",
    "Set__CFootIKNode_Definition_m_blendTime",
    "Get__CFootIKNode_Definition_m_childNodeIdx",
    "Set__CFootIKNode_Definition_m_childNodeIdx",
    "Get__CFootIKNode_Definition_m_enableNodeIdx",
    "Set__CFootIKNode_Definition_m_enableNodeIdx",
    "Get__CFootIKNode_Definition_m_isTargetInWorldSpace",
    "Set__CFootIKNode_Definition_m_isTargetInWorldSpace",
    "Get__CFootIKNode_Definition_m_swivelOffset",
    "Set__CFootIKNode_Definition_m_swivelOffset",
    "Get__CFootIKNode_Definition_m_leftPoleNodeIdx",
    "Set__CFootIKNode_Definition_m_leftPoleNodeIdx",
    "Get__CFootIKNode_Definition_m_rightPoleNodeIdx",
    "Set__CFootIKNode_Definition_m_rightPoleNodeIdx",
    "Get__CFootIKNode_Definition_m_leftTargetNodeIdx",
    "Set__CFootIKNode_Definition_m_leftTargetNodeIdx",
    "Get__CFootIKNode_Definition_m_rightTargetNodeIdx",
    "Set__CFootIKNode_Definition_m_rightTargetNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphFootstepEventIDNode",
    "To_AnimationGraphNodeDefinition_From_GraphFootstepEventIDNode",
    "CFtstpvntDNd_Definition_Add",
    "CFtstpvntDNd_Definition_SetRules",
    "Get__CFtstpvntDNd_Definition_m_sourceStateNodeIdx",
    "Set__CFtstpvntDNd_Definition_m_sourceStateNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphFootstepEventPercentageThroughNode",
    "To_AnimationGraphNodeDefinition_From_GraphFootstepEventPercentageThroughNode",
    "CFtstpvntPrcntgT_Definition_Add",
    "CFtstpvntPrcntgT_Definition_SetPhaseCondition",
    "CFtstpvntPrcntgT_Definition_SetRules",
    "Get__CFtstpvntPrcntgT_Definition_m_sourceStateNodeIdx",
    "Set__CFtstpvntPrcntgT_Definition_m_sourceStateNodeIdx",
    "CFrustum_Create",
    "CFrustum_Delete",
    "CFrustum_InitCamera",
    "CFrustum_InitCamera_1",
    "CFrustum_InitOrthoCamera",
    "CFrustum_SetCameraWidthHeight",
    "CFrustum_BuildFrustumFromVectors",
    "CFrustum_GetView",
    "CFrustum_GetProj",
    "CFrustum_GetInvProj",
    "CFrustum_GetReverseZProj",
    "CFrustum_GetInvReverseZProj",
    "CFrustum_GetViewProj",
    "CFrustum_GetInvViewProj",
    "CFrustum_GetInvReverseZViewProj",
    "CFrustum_GetInvReverseZViewProjTranspose",
    "CFrustum_GetReverseZViewProj",
    "CFrustum_GetReverseZViewProjTranspose",
    "CFrustum_BoundingVolumeIntersectsFrustum",
    "CFrustum_ScreenTransform",
    "CFrustum_WorldToView",
    "CFrustum_ViewToWorld",
    "CFrustum_IsOrthographic",
    "CFrustum_GetCameraPosition",
    "CFrustum_GetCameraAngles",
    "CFrustum_GetCameraNearPlane",
    "CFrustum_GetCameraFarPlane",
    "CFrustum_GetCameraFOV",
    "CFrustum_GetCameraAspect",
    "CFrustum_GetPlane",
    "CFrustum_ComputeScreenSize",
    "CGraphBuilder_Create",
    "CGraphBuilder_DeleteThis",
    "CGraphBuilder_GetErrorString",
    "CGraphBuilder_Compile",
    "CGraphBuilder_AddAnimation",
    "CGraphBuilder_AddReferencedGraph",
    "CGraphBuilder_InternID",
    "CGraphBuilder_SetSkeleton",
    "CGraphBuilder_SetSkeletonResource",
    "CGraphBuilder_SetAnimationResource",
    "CGraphBuilder_SetReferencedGraphResource",
    "CGraphBuilder_AddPersistentNode",
    "CGraphBuilder_AddControlParameter",
    "CGraphBuilder_AddParameterDescription",
    "CGraphBuilder_AddParameterOption",
    "CGraphBuilder_AddVirtualParameter",
    "CGraphBuilder_AddExternalGraphSlot",
    "CGraphBuilder_AddExternalPoseSlot",
    "CGrphvntCndtnNd_Condition_SetEventID",
    "CGrphvntCndtnNd_Condition_SetEventTypeCondition",
    "From_AnimationGraphNodeDefinition_To_GraphGraphEventConditionNode",
    "To_AnimationGraphNodeDefinition_From_GraphGraphEventConditionNode",
    "CGrphvntCndtnNd_Definition_Add",
    "CGrphvntCndtnNd_Definition_GetConditions",
    "CGrphvntCndtnNd_Definition_SetRules",
    "Get__CGrphvntCndtnNd_Definition_m_sourceStateNodeIdx",
    "Set__CGrphvntCndtnNd_Definition_m_sourceStateNodeIdx",
    "CHitBox_GetTag",
    "CHitBox_GetHullPlanes",
    "CHitBox_GetHullPointCount",
    "CHitBox_GetHullPoints",
    "Get__CHitBox_m_vMinBounds",
    "Set__CHitBox_m_vMinBounds",
    "Get__CHitBox_m_vMaxBounds",
    "Set__CHitBox_m_vMaxBounds",
    "Get__CHitBox_m_name",
    "Set__CHitBox_m_name",
    "Get__CHitBox_m_sSurfaceProperty",
    "Set__CHitBox_m_sSurfaceProperty",
    "Get__CHitBox_m_sBoneName",
    "Set__CHitBox_m_sBoneName",
    "Get__CHitBox_m_flShapeRadius",
    "Set__CHitBox_m_flShapeRadius",
    "Get__CHitBox_m_nBoneNameHash",
    "Set__CHitBox_m_nBoneNameHash",
    "Get__CHitBox_m_cRenderColor",
    "Set__CHitBox_m_cRenderColor",
    "Get__CHitBox_m_nHitBoxIndex",
    "Set__CHitBox_m_nHitBoxIndex",
    "Get__CHitBox_m_nShapeType",
    "Set__CHitBox_m_nShapeType",
    "Get__CHitBox_m_bForcedTransform",
    "Set__CHitBox_m_bForcedTransform",
    "Get__CHitBox_m_bTranslationOnly",
    "Set__CHitBox_m_bTranslationOnly",
    "Get__CHitBox_m_bVisible",
    "Set__CHitBox_m_bVisible",
    "Get__CHitBox_m_bSelected",
    "Set__CHitBox_m_bSelected",
    "CHitBoxSet_numhitboxes",
    "CHitBoxSet_pHitbox",
    "Get__CHitBoxSet_m_name",
    "Set__CHitBoxSet_m_name",
    "Get__CHitBoxSet_m_SourceFilename",
    "Set__CHitBoxSet_m_SourceFilename",
    "From_AnimationGraphNodeDefinition_To_GraphIDBasedClipSelectorNode",
    "To_AnimationGraphNodeDefinition_From_GraphIDBasedClipSelectorNode",
    "CDBsdClpSlctrNd_Definition_Add",
    "CDBsdClpSlctrNd_Definition_GetOptionIDs",
    "CDBsdClpSlctrNd_Definition_GetOptionNodeIndices",
    "Get__CDBsdClpSlctrNd_Definition_m_fallbackNodeIdx",
    "Set__CDBsdClpSlctrNd_Definition_m_fallbackNodeIdx",
    "Get__CDBsdClpSlctrNd_Definition_m_ignoreInvalidOptions",
    "Set__CDBsdClpSlctrNd_Definition_m_ignoreInvalidOptions",
    "Get__CDBsdClpSlctrNd_Definition_m_parameterNodeIdx",
    "Set__CDBsdClpSlctrNd_Definition_m_parameterNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphIDBasedSelectorNode",
    "To_AnimationGraphNodeDefinition_From_GraphIDBasedSelectorNode",
    "CDBsdSlctrNd_Definition_Add",
    "CDBsdSlctrNd_Definition_GetOptionIDs",
    "CDBsdSlctrNd_Definition_GetOptionNodeIndices",
    "Get__CDBsdSlctrNd_Definition_m_fallbackNodeIdx",
    "Set__CDBsdSlctrNd_Definition_m_fallbackNodeIdx",
    "Get__CDBsdSlctrNd_Definition_m_ignoreInvalidOptions",
    "Set__CDBsdSlctrNd_Definition_m_ignoreInvalidOptions",
    "Get__CDBsdSlctrNd_Definition_m_parameterNodeIdx",
    "Set__CDBsdSlctrNd_Definition_m_parameterNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphIDComparisonNode",
    "To_AnimationGraphNodeDefinition_From_GraphIDComparisonNode",
    "CDCmprsnNd_Definition_Add",
    "CDCmprsnNd_Definition_GetComparisionIDs",
    "CDCmprsnNd_Definition_SetComparison",
    "Get__CDCmprsnNd_Definition_m_inputValueNodeIdx",
    "Set__CDCmprsnNd_Definition_m_inputValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphIDEventConditionNode",
    "To_AnimationGraphNodeDefinition_From_GraphIDEventConditionNode",
    "CDvntCndtnNd_Definition_Add",
    "CDvntCndtnNd_Definition_GetEventIDs",
    "CDvntCndtnNd_Definition_SetRules",
    "Get__CDvntCndtnNd_Definition_m_sourceStateNodeIdx",
    "Set__CDvntCndtnNd_Definition_m_sourceStateNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphIDEventNode",
    "To_AnimationGraphNodeDefinition_From_GraphIDEventNode",
    "CIDEventNode_Definition_Add",
    "CIDEventNode_Definition_SetDefaultValue",
    "CIDEventNode_Definition_SetRules",
    "Get__CIDEventNode_Definition_m_sourceStateNodeIdx",
    "Set__CIDEventNode_Definition_m_sourceStateNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphIDEventPercentageThroughNode",
    "To_AnimationGraphNodeDefinition_From_GraphIDEventPercentageThroughNode",
    "CDvntPrcntgThrgh_Definition_Add",
    "CDvntPrcntgThrgh_Definition_SetEventID",
    "CDvntPrcntgThrgh_Definition_SetRules",
    "Get__CDvntPrcntgThrgh_Definition_m_sourceStateNodeIdx",
    "Set__CDvntPrcntgThrgh_Definition_m_sourceStateNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphIDSelectorNode",
    "To_AnimationGraphNodeDefinition_From_GraphIDSelectorNode",
    "CIDSelectorNode_Definition_Add",
    "CIDSelectorNode_Definition_GetConditionNodeIndices",
    "CIDSelectorNode_Definition_SetDefaultValue",
    "CIDSelectorNode_Definition_GetValues",
    "From_AnimationGraphNodeDefinition_To_GraphIDSwitchNode",
    "To_AnimationGraphNodeDefinition_From_GraphIDSwitchNode",
    "CIDSwitchNode_Definition_Add",
    "CIDSwitchNode_Definition_SetFalseValue",
    "CIDSwitchNode_Definition_SetTrueValue",
    "Get__CIDSwitchNode_Definition_m_falseValueNodeIdx",
    "Set__CIDSwitchNode_Definition_m_falseValueNodeIdx",
    "Get__CIDSwitchNode_Definition_m_switchValueNodeIdx",
    "Set__CIDSwitchNode_Definition_m_switchValueNodeIdx",
    "Get__CIDSwitchNode_Definition_m_trueValueNodeIdx",
    "Set__CIDSwitchNode_Definition_m_trueValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphIDToFloatNode",
    "To_AnimationGraphNodeDefinition_From_GraphIDToFloatNode",
    "CIDToFloatNode_Definition_Add",
    "CIDToFloatNode_Definition_GetIDs",
    "CIDToFloatNode_Definition_GetValues",
    "Get__CIDToFloatNode_Definition_m_defaultValue",
    "Set__CIDToFloatNode_Definition_m_defaultValue",
    "Get__CIDToFloatNode_Definition_m_inputValueNodeIdx",
    "Set__CIDToFloatNode_Definition_m_inputValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphIsExternalGraphSlotFilledNode",
    "To_AnimationGraphNodeDefinition_From_GraphIsExternalGraphSlotFilledNode",
    "CsxtrnlGrphSltFl_Definition_Add",
    "Get__CsxtrnlGrphSltFl_Definition_m_externalGraphNodeIdx",
    "Set__CsxtrnlGrphSltFl_Definition_m_externalGraphNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphIsTargetSetNode",
    "To_AnimationGraphNodeDefinition_From_GraphIsTargetSetNode",
    "CIsTargetSetNode_Definition_Add",
    "Get__CIsTargetSetNode_Definition_m_inputValueNodeIdx",
    "Set__CIsTargetSetNode_Definition_m_inputValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphLayerBlendNode",
    "To_AnimationGraphNodeDefinition_From_GraphLayerBlendNode",
    "CLayerBlendNode_Definition_Add",
    "CLayerBlendNode_Definition_GetLayerDefinitions",
    "Get__CLayerBlendNode_Definition_m_baseNodeIdx",
    "Set__CLayerBlendNode_Definition_m_baseNodeIdx",
    "Get__CLayerBlendNode_Definition_m_onlySampleBaseRootMotion",
    "Set__CLayerBlendNode_Definition_m_onlySampleBaseRootMotion",
    "CLayerBlendNode_LayerDefinition_SetBlendMode",
    "Get__CLayerBlendNode_LayerDefinition_m_boneMaskValueNodeIdx",
    "Set__CLayerBlendNode_LayerDefinition_m_boneMaskValueNodeIdx",
    "Get__CLayerBlendNode_LayerDefinition_m_ignoreEvents",
    "Set__CLayerBlendNode_LayerDefinition_m_ignoreEvents",
    "Get__CLayerBlendNode_LayerDefinition_m_inputNodeIdx",
    "Set__CLayerBlendNode_LayerDefinition_m_inputNodeIdx",
    "Get__CLayerBlendNode_LayerDefinition_m_isStateMachineLayer",
    "Set__CLayerBlendNode_LayerDefinition_m_isStateMachineLayer",
    "Get__CLayerBlendNode_LayerDefinition_m_isSynchronized",
    "Set__CLayerBlendNode_LayerDefinition_m_isSynchronized",
    "Get__CLayerBlendNode_LayerDefinition_m_rootMotionWeightValueNodeIdx",
    "Set__CLayerBlendNode_LayerDefinition_m_rootMotionWeightValueNodeIdx",
    "Get__CLayerBlendNode_LayerDefinition_m_weightValueNodeIdx",
    "Set__CLayerBlendNode_LayerDefinition_m_weightValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphLookAtChainNode",
    "To_AnimationGraphNodeDefinition_From_GraphLookAtChainNode",
    "CLookAtChainNode_Definition_Add",
    "CLookAtChainNode_Definition_GetBoneIDs",
    "CLookAtChainNode_Definition_SetReferenceBoneID",
    "CLookAtChainNode_Definition_GetWeights",
    "Get__CLookAtChainNode_Definition_m_childNodeIdx",
    "Set__CLookAtChainNode_Definition_m_childNodeIdx",
    "Get__CLookAtChainNode_Definition_m_pitchLimit",
    "Set__CLookAtChainNode_Definition_m_pitchLimit",
    "Get__CLookAtChainNode_Definition_m_pitchNodeIdx",
    "Set__CLookAtChainNode_Definition_m_pitchNodeIdx",
    "Get__CLookAtChainNode_Definition_m_targetNodeIdx",
    "Set__CLookAtChainNode_Definition_m_targetNodeIdx",
    "Get__CLookAtChainNode_Definition_m_positionNodeIdx",
    "Set__CLookAtChainNode_Definition_m_positionNodeIdx",
    "Get__CLookAtChainNode_Definition_m_isWorldSpaceTarget",
    "Set__CLookAtChainNode_Definition_m_isWorldSpaceTarget",
    "Get__CLookAtChainNode_Definition_m_referenceRotation",
    "Set__CLookAtChainNode_Definition_m_referenceRotation",
    "Get__CLookAtChainNode_Definition_m_weightNodeIdx",
    "Set__CLookAtChainNode_Definition_m_weightNodeIdx",
    "Get__CLookAtChainNode_Definition_m_yawLimit",
    "Set__CLookAtChainNode_Definition_m_yawLimit",
    "Get__CLookAtChainNode_Definition_m_yawNodeIdx",
    "Set__CLookAtChainNode_Definition_m_yawNodeIdx",
    "CMtrlSystm2ppSys_Create",
    "CMtrlSystm2ppSys_Destroy",
    "CMtrlSystm2ppSys_Init",
    "CMtrlSystm2ppSys_InitWithoutMaterialSystem",
    "CMtrlSystm2ppSys_InitFinishSetupMaterialSystem",
    "CMtrlSystm2ppSys_SuppressStartupManifestLoad",
    "CMtrlSystm2ppSys_SetModuleSearchPath",
    "CMtrlSystm2ppSys_SetModGameSubdir",
    "CMtrlSystm2ppSys_SetModFromFileName",
    "CMtrlSystm2ppSys_DisableModPathCheck",
    "CMtrlSystm2ppSys_SetInitializationPhase",
    "CMtrlSystm2ppSys_GetInitializationPhase",
    "CMtrlSystm2ppSys_PreShutdown",
    "CMtrlSystm2ppSys_InitSDL",
    "CMtrlSystm2ppSys_ShutdownSDL",
    "CMtrlSystm2ppSys_IsConsoleApp",
    "CMtrlSystm2ppSys_IsGameApp",
    "CMtrlSystm2ppSys_SetDedicatedServer",
    "CMtrlSystm2ppSys_IsDedicatedServer",
    "CMtrlSystm2ppSys_GetContentPath",
    "CMtrlSystm2ppSys_GetModGameSubdir",
    "CMtrlSystm2ppSys_SetInToolsMode",
    "CMtrlSystm2ppSys_IsInToolsMode",
    "CMtrlSystm2ppSys_IsInDeveloperMode",
    "CMtrlSystm2ppSys_IsInVRMode",
    "CMtrlSystm2ppSys_SuppressCOMInitialization",
    "CMtrlSystm2ppSys_IsRunningOnCustomerMachine",
    "CMtrlSystm2ppSys_AddSystem",
    "CMtrlSystm2ppSys_SetInTestMode",
    "CMtrlSystm2ppSys_IsInTestMode",
    "CMtrlSystm2ppSys_SetInStandaloneApp",
    "CMtrlSystm2ppSys_IsStandaloneApp",
    "CMtrlSystm2ppSys_SetSteamAppId",
    "CMtrlSystm2ppSys_GetSteamAppId",
    "CModel_DestroyStrongHandle",
    "CModel_IsStrongHandleValid",
    "CModel_IsError",
    "CModel_IsStrongHandleLoaded",
    "CModel_CopyStrongHandle",
    "CModel_GetBindingPtr",
    "CModel_GetGuid",
    "CModel_GetModelName",
    "CModel_GetBaseModelName",
    "CModel_GetSkeletonName",
    "CModel_GetBaseModel",
    "CModel_IsTranslucent",
    "CModel_IsTranslucentTwoPass",
    "CModel_HasPhysics",
    "CModel_FindModelSubKey",
    "CModel_GetAttachmentTransform",
    "CModel_GetAttachmentNameFromIndex",
    "CModel_GetBodyPartForName",
    "CModel_GetBodyPartName",
    "CModel_GetNumBodyParts",
    "CModel_GetNumBodyPartMeshes",
    "CModel_GetBodyPartMask",
    "CModel_GetBodyPartMeshMask",
    "CModel_FindMeshIndexForMask",
    "CModel_GetNumMeshGroups",
    "CModel_GetDefaultMeshGroupMask",
    "CModel_GetMeshGroupMaskForMesh",
    "CModel_GetBodyPartMeshName",
    "CModel_GetNumMaterialGroups",
    "CModel_GetMaterialGroupName",
    "CModel_GetMaterialGroupIndex",
    "CModel_GetNumMaterialsInGroup",
    "CModel_GetMaterialInGroup",
    "CModel_GetNumSceneObjects",
    "CModel_GetNumDrawCalls",
    "CModel_GetSceneObjectBounds",
    "CModel_GetMaterial",
    "CModel_GetDrawCallFlags",
    "CModel_GetTotalMeshCounts",
    "CModel_GetMeshInfo",
    "CModel_GetMeshName",
    "CModel_GetDrawCallInfo",
    "CModel_GetDrawCallMaterial",
    "CModel_GetNumMeshes",
    "CModel_ComputeMaxLODLevelUsedByModel",
    "CModel_LODLevelForScreenSize",
    "CModel_GetLODSwitchDistanceCount",
    "CModel_GetLODSwitchDistance",
    "CModel_GetBoneRenderBounds",
    "CModel_GetMeshBounds",
    "CModel_GetPhysicsBounds",
    "CModel_GetModelRenderBounds",
    "CModel_NumBones",
    "CModel_FindBoneIndex",
    "CModel_FindBoneIndexByHash",
    "CModel_boneName",
    "CModel_boneParent",
    "CModel_GetBoneTransform",
    "CModel_bonePosParentSpace",
    "CModel_boneRotParentSpace",
    "CModel_NumFlexControllers",
    "CModel_GetFlexControllerName",
    "CModel_GetVisemeIndex",
    "CModel_GetVisemeMorph",
    "CModel_GetNumAnim",
    "CModel_GetAnimationName",
    "CModel_GetNumWeightlists",
    "CModel_GetWeightlistName",
    "CModel_GetSequenceNames",
    "CModel_HasSceneObjects",
    "CModel_MeshTrace",
    "CModel_MeshTraceAll",
    "CModel_GetAnimationGraph",
    "CModel_GetAnimationGraph2",
    "CModel_GetAnimationGraphName",
    "CModel_GetPhysicsContainer",
    "CModel_FindHitboxSetByName",
    "CModel_FindHitboxSetIndexByName",
    "CModel_GetHitboxSetByIndex",
    "CModel_GetBoneIndexForHitbox",
    "CModel_GetHitboxSetCount",
    "CModel_HasSkinnedMeshes",
    "CModel_HasAnimationDrivenFlexes",
    "CModel_boneFlags",
    "CModel_GetNumAttachments",
    "CModel_GetAttachment",
    "CModel_GetMaterialIndexCount",
    "CModel_GetMaterialByIndex",
    "CMdlnmtnnstnc_Create",
    "CMdlnmtnnstnc_Destroy",
    "CMdlnmtnnstnc_SetModel",
    "CMdlnmtnnstnc_SetTransform",
    "CMdlnmtnnstnc_GetPose",
    "CMdlnmtnnstnc_GetRenderBoneBoxes",
    "CMdlnmtnnstnc_InitAnimation",
    "CMdlnmtnnstnc_Update",
    "CMdlnmtnnstnc_SetBindPose",
    "CMdlnmtnnstnc_MergeFrom",
    "CMdlnmtnnstnc_CalculateWorldSpaceBones",
    "CMdlnmtnnstnc_FinishUpdate",
    "CMdlnmtnnstnc_SetWorldSpaceRenderBoneTransform",
    "CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransform",
    "CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransform_1",
    "CMdlnmtnnstnc_GetWorldSpaceRenderBonePreviousTransform",
    "CMdlnmtnnstnc_GetWorldSpaceRenderBonePreviousTransform_1",
    "CMdlnmtnnstnc_GetLocalSpaceRenderBoneTransform",
    "CMdlnmtnnstnc_GetLocalSpaceRenderBoneTransform_1",
    "CMdlnmtnnstnc_GetWorldSpaceAnimationTransform",
    "CMdlnmtnnstnc_TryGetWorldSpaceRenderBoneTransform",
    "CMdlnmtnnstnc_TryGetLocalSpaceRenderBoneTransform",
    "CMdlnmtnnstnc_TryGetWorldSpaceAnimationTransform",
    "CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransforms",
    "CMdlnmtnnstnc_GetWorldSpaceRenderBonePreviousTransforms",
    "CMdlnmtnnstnc_GetClosestBoneIndex",
    "CMdlnmtnnstnc_GetParentSpaceBone",
    "CMdlnmtnnstnc_GetParentSpaceBones",
    "CMdlnmtnnstnc_SetParentSpaceBone",
    "CMdlnmtnnstnc_ResetGraphParameters",
    "CMdlnmtnnstnc_SetAnimGraphChangedCallback",
    "CMdlnmtnnstnc_SetAnimGraph",
    "CMdlnmtnnstnc_SetAnimGraph_1",
    "CMdlnmtnnstnc_GetAnimGraph",
    "CMdlnmtnnstnc_SetAnimGraph2",
    "CMdlnmtnnstnc_SetAnimGraph2ControllerCreatedCallback",
    "CMdlnmtnnstnc_GetAnimGraph2Controller",
    "CMdlnmtnnstnc_GetAnimGraph2UpdateTimeMs",
    "CMdlnmtnnstnc_SetLowDetailAnimation",
    "CMdlnmtnnstnc_IsLowDetailAnimation",
    "CMdlnmtnnstnc_SBox_SetFlexOverride",
    "CMdlnmtnnstnc_SBox_SetFlexOverride_1",
    "CMdlnmtnnstnc_SBox_GetFlexOverride",
    "CMdlnmtnnstnc_SBox_GetFlexOverride_1",
    "CMdlnmtnnstnc_SBox_ClearFlexOverride",
    "CMdlnmtnnstnc_SBox_ClearFlexOverride_1",
    "CMdlnmtnnstnc_SBox_ClearFlexOverride_2",
    "CMdlnmtnnstnc_DirectPlayback_PlaySequence",
    "CMdlnmtnnstnc_DirectPlayback_PlaySequence_1",
    "CMdlnmtnnstnc_DirectPlayback_CancelSequence",
    "CMdlnmtnnstnc_DirectPlayback_GetSequenceCycle",
    "CMdlnmtnnstnc_DirectPlayback_GetSequence",
    "CMdlnmtnnstnc_DirectPlayback_SetSequenceStartTime",
    "CMdlnmtnnstnc_DirectPlayback_GetSequenceDuration",
    "CMdlnmtnnstnc_SBox_GetAttachment",
    "CMdlnmtnnstnc_GetLocalAttachments",
    "CMdlnmtnnstnc_SetShouldUseAnimGraph",
    "CMdlnmtnnstnc_GetShouldUseAnimGraph",
    "CMdlnmtnnstnc_GetSequence",
    "CMdlnmtnnstnc_SetSequence",
    "CMdlnmtnnstnc_GetSequenceDuration",
    "CMdlnmtnnstnc_GetSequenceCycle",
    "CMdlnmtnnstnc_SetSequenceCycle",
    "CMdlnmtnnstnc_SetSequenceLooping",
    "CMdlnmtnnstnc_IsSequenceFinished",
    "CMdlnmtnnstnc_SetSequenceBlending",
    "CMdlnmtnnstnc_GetPlaybackRate",
    "CMdlnmtnnstnc_SetPlaybackRate",
    "CMdlnmtnnstnc_PendingAnimationEvents",
    "CMdlnmtnnstnc_RunAnimationEvents",
    "CMdlnmtnnstnc_DispatchTagEvents",
    "CMdlnmtnnstnc_ClearPhysicsBones",
    "CMdlnmtnnstnc_SetPhysicsBone",
    "CMdlnmtnnstnc_HasPhysicsBones",
    "CMdlnmtnnstnc_GetRootMotion",
    "CMdlnmtnnstnc_GetDeltaTime",
    "CMdlnmtnnstnc_GetAnimParameter",
    "CMdlnmtnnstnc_GetAnimParameter_1",
    "CModelBuilder_DeleteThis",
    "CModelBuilder_Create",
    "CModelBuilder_SetMass",
    "CModelBuilder_SetHullBounds",
    "CModelBuilder_SetViewBounds",
    "CModelBuilder_SetEyePosition",
    "CModelBuilder_SetMaxEyeDeflection",
    "CModelBuilder_WriteQuaternionConstraint",
    "CModelBuilder_ReadModelKeyValues",
    "CModelBuilder_SetModelKeyValues",
    "CModelBuilder_SetModelKeyValueText",
    "CModelBuilder_SetLODSwitchDistance",
    "CModelBuilder_AddRunTimeMesh",
    "CModelBuilder_AddRunTimeBone",
    "CModelBuilder_AddRunTimeAttachment",
    "CModelBuilder_AddMeshGroup",
    "CModelBuilder_AddMaterialGroup",
    "CModelBuilder_AddHitBox",
    "CModelBuilder_SetDefaultMeshGroupMask",
    "CModelBuilder_SetPhysics_Runtime",
    "CModelBuilder_AppendSkeletonsFromChildResources",
    "CModelBuilder_AddAnimationGroupRuntime",
    "CModelBuilder_SetTraceMesh",
    "CModelBuilder_CreateRuntimeModel",
    "From_AnimationGraphNodeDefinition_To_GraphNotNode",
    "To_AnimationGraphNodeDefinition_From_GraphNotNode",
    "CNotNode_Definition_Add",
    "Get__CNotNode_Definition_m_inputValueNodeIdx",
    "Set__CNotNode_Definition_m_inputValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphOrNode",
    "To_AnimationGraphNodeDefinition_From_GraphOrNode",
    "COrNode_Definition_Add",
    "COrNode_Definition_GetConditionNodeIndices",
    "From_AnimationGraphNodeDefinition_To_GraphOrientationWarpNode",
    "To_AnimationGraphNodeDefinition_From_GraphOrientationWarpNode",
    "CrnttnWrpNd_Definition_Add",
    "CrnttnWrpNd_Definition_SetAlignmentMode",
    "CrnttnWrpNd_Definition_SetSamplingMode",
    "Get__CrnttnWrpNd_Definition_m_clipReferenceNodeIdx",
    "Set__CrnttnWrpNd_Definition_m_clipReferenceNodeIdx",
    "Get__CrnttnWrpNd_Definition_m_isOffsetNode",
    "Set__CrnttnWrpNd_Definition_m_isOffsetNode",
    "Get__CrnttnWrpNd_Definition_m_isOffsetRelativeToCharacter",
    "Set__CrnttnWrpNd_Definition_m_isOffsetRelativeToCharacter",
    "Get__CrnttnWrpNd_Definition_m_targetValueNodeIdx",
    "Set__CrnttnWrpNd_Definition_m_targetValueNodeIdx",
    "Get__CPrmtrzdBlndNd_BlendRange_m_inputIdx0",
    "Set__CPrmtrzdBlndNd_BlendRange_m_inputIdx0",
    "Get__CPrmtrzdBlndNd_BlendRange_m_inputIdx1",
    "Set__CPrmtrzdBlndNd_BlendRange_m_inputIdx1",
    "Get__CPrmtrzdBlndNd_BlendRange_m_paramRangeEnd",
    "Set__CPrmtrzdBlndNd_BlendRange_m_paramRangeEnd",
    "Get__CPrmtrzdBlndNd_BlendRange_m_paramRangeStart",
    "Set__CPrmtrzdBlndNd_BlendRange_m_paramRangeStart",
    "From_AnimationGraphNodeDefinition_To_GraphParameterizedClipSelectorNode",
    "To_AnimationGraphNodeDefinition_From_GraphParameterizedClipSelectorNode",
    "CPrmtrzdClpSlctr_Definition_Add",
    "CPrmtrzdClpSlctr_Definition_GetOptionNodeIndices",
    "CPrmtrzdClpSlctr_Definition_GetOptionWeights",
    "Get__CPrmtrzdClpSlctr_Definition_m_hasWeightsSet",
    "Set__CPrmtrzdClpSlctr_Definition_m_hasWeightsSet",
    "Get__CPrmtrzdClpSlctr_Definition_m_ignoreInvalidOptions",
    "Set__CPrmtrzdClpSlctr_Definition_m_ignoreInvalidOptions",
    "Get__CPrmtrzdClpSlctr_Definition_m_parameterNodeIdx",
    "Set__CPrmtrzdClpSlctr_Definition_m_parameterNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphParameterizedSelectorNode",
    "To_AnimationGraphNodeDefinition_From_GraphParameterizedSelectorNode",
    "CPrmtrzdSlctrNd_Definition_Add",
    "CPrmtrzdSlctrNd_Definition_GetOptionNodeIndices",
    "CPrmtrzdSlctrNd_Definition_GetOptionWeights",
    "Get__CPrmtrzdSlctrNd_Definition_m_hasWeightsSet",
    "Set__CPrmtrzdSlctrNd_Definition_m_hasWeightsSet",
    "Get__CPrmtrzdSlctrNd_Definition_m_ignoreInvalidOptions",
    "Set__CPrmtrzdSlctrNd_Definition_m_ignoreInvalidOptions",
    "Get__CPrmtrzdSlctrNd_Definition_m_parameterNodeIdx",
    "Set__CPrmtrzdSlctrNd_Definition_m_parameterNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphPassthroughNode",
    "To_AnimationGraphNodeDefinition_From_GraphPassthroughNode",
    "CPassthroughNode_Definition_Add",
    "Get__CPassthroughNode_Definition_m_childNodeIdx",
    "Set__CPassthroughNode_Definition_m_childNodeIdx",
    "CPathEffect_Create",
    "CPathEffect_Dispose",
    "CPathEffect_Apply",
    "CPhysBodyDesc_SetBoneName",
    "CPhysBodyDesc_SetSurface",
    "CPhysBodyDesc_SetBindPose",
    "CPhysBodyDesc_AddSphere",
    "CPhysBodyDesc_AddCapsule",
    "CPhysBodyDesc_AddBox",
    "CPhysBodyDesc_AddHull",
    "CPhysBodyDesc_AddHull_1",
    "CPhysBodyDesc_AddMesh",
    "Get__CPhysBodyDesc_m_flMass",
    "Set__CPhysBodyDesc_m_flMass",
    "Get__CPhysBodyDesc_m_flInertiaScale",
    "Set__CPhysBodyDesc_m_flInertiaScale",
    "Get__CPhysBodyDesc_m_flLinearDamping",
    "Set__CPhysBodyDesc_m_flLinearDamping",
    "Get__CPhysBodyDesc_m_flAngularDamping",
    "Set__CPhysBodyDesc_m_flAngularDamping",
    "CPhysBdyDscrry_DeleteThis",
    "CPhysBdyDscrry_Create",
    "CPhysBdyDscrry_Get",
    "CPhysBdyDscrry_GetJoint",
    "CPhysBdyDscrry_AddSurface",
    "CPhysSrfcPrprts_UpdatePhysics",
    "Get__CPhysSrfcPrprts_m_name",
    "Set__CPhysSrfcPrprts_m_name",
    "Get__CPhysSrfcPrprts_m_nameHash",
    "Set__CPhysSrfcPrprts_m_nameHash",
    "Get__CPhysSrfcPrprts_m_baseNameHash",
    "Set__CPhysSrfcPrprts_m_baseNameHash",
    "Get__CPhysSrfcPrprts_m_nIndex",
    "Set__CPhysSrfcPrprts_m_nIndex",
    "Get__CPhysSrfcPrprts_m_nBaseIndex",
    "Set__CPhysSrfcPrprts_m_nBaseIndex",
    "Get__CPhysSrfcPrprts_m_AudioSurface",
    "Set__CPhysSrfcPrprts_m_AudioSurface",
    "Get__CPhysSrfcPrprts_m_bHasScrapeSounds",
    "Set__CPhysSrfcPrprts_m_bHasScrapeSounds",
    "Get__CPhysSrfcPrprts_m_bHidden",
    "Set__CPhysSrfcPrprts_m_bHidden",
    "Get__CPhysSrfcPrprts_m_description",
    "Set__CPhysSrfcPrprts_m_description",
    "CPhysicsData_DestroyStrongHandle",
    "CPhysicsData_IsStrongHandleValid",
    "CPhysicsData_IsError",
    "CPhysicsData_IsStrongHandleLoaded",
    "CPhysicsData_CopyStrongHandle",
    "CPhysicsData_GetBindingPtr",
    "CPhysicsData_GetGuid",
    "CPhysicsData_GetResourceName",
    "CPhysicsData_GetChecksum",
    "CPhysicsData_GetBoneCount",
    "CPhysicsData_GetBoneName",
    "CPhysicsData_GetPartCount",
    "CPhysicsData_GetBoneHash",
    "CPhysicsData_GetBindPose",
    "CPhysicsData_GetPart",
    "CPhysicsData_GetSurfaceProperties",
    "CPhysicsData_GetSurfacePropertiesCount",
    "CPhysicsData_GetCollisionAttributeCount",
    "CPhysicsData_GetTag",
    "CPhysicsData_GetTagCount",
    "CPhysicsData_GetJointCount",
    "CPhysicsData_GetJoint",
    "Get__CPhysicsData_m_nFlags",
    "Set__CPhysicsData_m_nFlags",
    "CPitchShiftFFT_Create",
    "CPitchShiftFFT_Dispose",
    "CPitchShiftFFT_Process",
    "CQueryResult_DeleteThis",
    "CQueryResult_Create",
    "CQueryResult_Count",
    "CQueryResult_Element",
    "CQueryResult_BodyAt",
    "CQueryResult_RemoveAll",
    "From_AnimationGraphNodeDefinition_To_GraphReferencePoseNode",
    "To_AnimationGraphNodeDefinition_From_GraphReferencePoseNode",
    "CRfrncPsNd_Definition_Add",
    "From_AnimationGraphNodeDefinition_To_GraphReferencedGraphNode",
    "To_AnimationGraphNodeDefinition_From_GraphReferencedGraphNode",
    "CRfrncdGrphNd_Definition_Add",
    "Get__CRfrncdGrphNd_Definition_m_fallbackNodeIdx",
    "Set__CRfrncdGrphNd_Definition_m_fallbackNodeIdx",
    "Get__CRfrncdGrphNd_Definition_m_referencedGraphIdx",
    "Set__CRfrncdGrphNd_Definition_m_referencedGraphIdx",
    "CRndrttrbts_DeleteThis",
    "CRndrttrbts_Create",
    "CRndrttrbts_SetFloatValue",
    "CRndrttrbts_GetFloatValue",
    "CRndrttrbts_DeleteFloatValue",
    "CRndrttrbts_SetVector2DValue",
    "CRndrttrbts_DeleteVector2DValue",
    "CRndrttrbts_SetVectorValue",
    "CRndrttrbts_GetVectorValue",
    "CRndrttrbts_SetVector4DValue",
    "CRndrttrbts_GetVector4DValue",
    "CRndrttrbts_DeleteVector4DValue",
    "CRndrttrbts_SetVMatrixValue",
    "CRndrttrbts_GetVMatrixValue",
    "CRndrttrbts_SetStringValue",
    "CRndrttrbts_SetIntValue",
    "CRndrttrbts_GetIntValue",
    "CRndrttrbts_DeleteIntValue",
    "CRndrttrbts_SetComboValue",
    "CRndrttrbts_GetComboValue",
    "CRndrttrbts_SetBoolValue",
    "CRndrttrbts_GetBoolValue",
    "CRndrttrbts_ClearTextureValue",
    "CRndrttrbts_SetSamplerValue",
    "CRndrttrbts_SetPtrValue",
    "CRndrttrbts_SetIntVector4DValue",
    "CRndrttrbts_MergeToPtr",
    "CRndrttrbts_IsEmpty",
    "CRndrttrbts_AreEqual",
    "CRndrttrbts_SetParent",
    "CRndrttrbts_Clear",
    "CRenderMesh_DestroyStrongHandle",
    "CRenderMesh_IsStrongHandleValid",
    "CRenderMesh_IsError",
    "CRenderMesh_IsStrongHandleLoaded",
    "CRenderMesh_CopyStrongHandle",
    "CRenderMesh_GetBindingPtr",
    "CRenderMesh_GetGuid",
    "CReverbEffect_Create",
    "CReverbEffect_Dispose",
    "CReverbEffect_Apply",
    "From_AnimationGraphNodeDefinition_To_GraphRootMotionOverrideNode",
    "To_AnimationGraphNodeDefinition_From_GraphRootMotionOverrideNode",
    "CRtMtnvrrdNd_Definition_Add",
    "Get__CRtMtnvrrdNd_Definition_m_angularVelocityLimitNodeIdx",
    "Set__CRtMtnvrrdNd_Definition_m_angularVelocityLimitNodeIdx",
    "Get__CRtMtnvrrdNd_Definition_m_childNodeIdx",
    "Set__CRtMtnvrrdNd_Definition_m_childNodeIdx",
    "Get__CRtMtnvrrdNd_Definition_m_desiredFacingDirectionNodeIdx",
    "Set__CRtMtnvrrdNd_Definition_m_desiredFacingDirectionNodeIdx",
    "Get__CRtMtnvrrdNd_Definition_m_desiredMovingVelocityNodeIdx",
    "Set__CRtMtnvrrdNd_Definition_m_desiredMovingVelocityNodeIdx",
    "Get__CRtMtnvrrdNd_Definition_m_linearVelocityLimitNodeIdx",
    "Set__CRtMtnvrrdNd_Definition_m_linearVelocityLimitNodeIdx",
    "Get__CRtMtnvrrdNd_Definition_m_maxAngularVelocity",
    "Set__CRtMtnvrrdNd_Definition_m_maxAngularVelocity",
    "Get__CRtMtnvrrdNd_Definition_m_maxLinearVelocity",
    "Set__CRtMtnvrrdNd_Definition_m_maxLinearVelocity",
    "Get__CRtMtnvrrdNd_Definition_m_overrideFlags",
    "Set__CRtMtnvrrdNd_Definition_m_overrideFlags",
    "From_AnimationGraphNodeDefinition_To_GraphScaleNode",
    "To_AnimationGraphNodeDefinition_From_GraphScaleNode",
    "CScaleNode_Definition_Add",
    "Get__CScaleNode_Definition_m_childNodeIdx",
    "Set__CScaleNode_Definition_m_childNodeIdx",
    "Get__CScaleNode_Definition_m_enableNodeIdx",
    "Set__CScaleNode_Definition_m_enableNodeIdx",
    "Get__CScaleNode_Definition_m_maskNodeIdx",
    "Set__CScaleNode_Definition_m_maskNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphSelectorNode",
    "To_AnimationGraphNodeDefinition_From_GraphSelectorNode",
    "CSelectorNode_Definition_Add",
    "CSelectorNode_Definition_GetConditionNodeIndices",
    "CSelectorNode_Definition_GetOptionNodeIndices",
    "CSmplPCMWvDt_Create",
    "CSmplPCMWvDt_Dispose",
    "CSmplPCMWvDt_ParseMP3File",
    "CSmplPCMWvDt_ParseOGGFile",
    "CSmplPCMWvDt_TakePCMData",
    "Get__CSmplPCMWvDt_m_nFormat",
    "Set__CSmplPCMWvDt_m_nFormat",
    "Get__CSmplPCMWvDt_m_nSampleRate",
    "Set__CSmplPCMWvDt_m_nSampleRate",
    "Get__CSmplPCMWvDt_m_nChannels",
    "Set__CSmplPCMWvDt_m_nChannels",
    "Get__CSmplPCMWvDt_m_nSampleCount",
    "Set__CSmplPCMWvDt_m_nSampleCount",
    "Get__CSmplPCMWvDt_m_nBits",
    "Set__CSmplPCMWvDt_m_nBits",
    "Get__CSmplPCMWvDt_m_flDuration",
    "Set__CSmplPCMWvDt_m_flDuration",
    "From_AnimationGraphNodeDefinition_To_GraphSpeedScaleNode",
    "To_AnimationGraphNodeDefinition_From_GraphSpeedScaleNode",
    "CSpeedScaleNode_Definition_Add",
    "Get__CSpeedScaleNode_Definition_m_childNodeIdx",
    "Set__CSpeedScaleNode_Definition_m_childNodeIdx",
    "Get__CSpeedScaleNode_Definition_m_inputValueNodeIdx",
    "Set__CSpeedScaleNode_Definition_m_inputValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphStateCompletedConditionNode",
    "To_AnimationGraphNodeDefinition_From_GraphStateCompletedConditionNode",
    "CSttCmpltdCndtnN_Definition_Add",
    "Get__CSttCmpltdCndtnN_Definition_m_sourceStateNodeIdx",
    "Set__CSttCmpltdCndtnN_Definition_m_sourceStateNodeIdx",
    "Get__CSttCmpltdCndtnN_Definition_m_transitionDuration",
    "Set__CSttCmpltdCndtnN_Definition_m_transitionDuration",
    "Get__CSttCmpltdCndtnN_Definition_m_transitionDurationOverrideNodeIdx",
    "Set__CSttCmpltdCndtnN_Definition_m_transitionDurationOverrideNodeIdx",
    "Get__CSttCmpltdCndtnN_Definition_m_requireFullyInState",
    "Set__CSttCmpltdCndtnN_Definition_m_requireFullyInState",
    "From_AnimationGraphNodeDefinition_To_GraphStateMachineNode",
    "To_AnimationGraphNodeDefinition_From_GraphStateMachineNode",
    "CSttMchnNd_Definition_Add",
    "CSttMchnNd_Definition_GetStateDefinition",
    "Get__CSttMchnNd_Definition_m_defaultStateIndex",
    "Set__CSttMchnNd_Definition_m_defaultStateIndex",
    "CSttMchnNd_StateDefinition_GetTransitionDefinition",
    "Get__CSttMchnNd_StateDefinition_m_entryConditionNodeIdx",
    "Set__CSttMchnNd_StateDefinition_m_entryConditionNodeIdx",
    "Get__CSttMchnNd_StateDefinition_m_stateNodeIdx",
    "Set__CSttMchnNd_StateDefinition_m_stateNodeIdx",
    "Get__CSttMchnNd_TrnstnDfntn_m_canBeForced",
    "Set__CSttMchnNd_TrnstnDfntn_m_canBeForced",
    "Get__CSttMchnNd_TrnstnDfntn_m_conditionNodeIdx",
    "Set__CSttMchnNd_TrnstnDfntn_m_conditionNodeIdx",
    "Get__CSttMchnNd_TrnstnDfntn_m_targetStateIdx",
    "Set__CSttMchnNd_TrnstnDfntn_m_targetStateIdx",
    "Get__CSttMchnNd_TrnstnDfntn_m_transitionNodeIdx",
    "Set__CSttMchnNd_TrnstnDfntn_m_transitionNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphStateNode",
    "To_AnimationGraphNodeDefinition_From_GraphStateNode",
    "CStateNode_Definition_Add",
    "CStateNode_Definition_GetEntryEvents",
    "CStateNode_Definition_GetExitEvents",
    "CStateNode_Definition_GetFullyInStateEvents",
    "CStateNode_Definition_GetTimedElapsedEvents",
    "CStateNode_Definition_GetTimedRemainingEvents",
    "Get__CStateNode_Definition_m_childNodeIdx",
    "Set__CStateNode_Definition_m_childNodeIdx",
    "Get__CStateNode_Definition_m_isOffState",
    "Set__CStateNode_Definition_m_isOffState",
    "Get__CStateNode_Definition_m_layerBoneMaskNodeIdx",
    "Set__CStateNode_Definition_m_layerBoneMaskNodeIdx",
    "Get__CStateNode_Definition_m_layerRootMotionWeightNodeIdx",
    "Set__CStateNode_Definition_m_layerRootMotionWeightNodeIdx",
    "Get__CStateNode_Definition_m_layerWeightNodeIdx",
    "Set__CStateNode_Definition_m_layerWeightNodeIdx",
    "Get__CStateNode_Definition_m_useActualElapsedTimeInStateForTimedEvents",
    "Set__CStateNode_Definition_m_useActualElapsedTimeInStateForTimedEvents",
    "CStateNode_TimedEvent_SetComparisonOperator",
    "CStateNode_TimedEvent_SetID",
    "Get__CStateNode_TimedEvent_m_timeValue",
    "Set__CStateNode_TimedEvent_m_timeValue",
    "From_AnimationGraphNodeDefinition_To_GraphSyncEventIndexConditionNode",
    "To_AnimationGraphNodeDefinition_From_GraphSyncEventIndexConditionNode",
    "CSyncvntndxCndtn_Definition_Add",
    "CSyncvntndxCndtn_Definition_SetTriggerMode",
    "Get__CSyncvntndxCndtn_Definition_m_sourceStateNodeIdx",
    "Set__CSyncvntndxCndtn_Definition_m_sourceStateNodeIdx",
    "Get__CSyncvntndxCndtn_Definition_m_syncEventIdx",
    "Set__CSyncvntndxCndtn_Definition_m_syncEventIdx",
    "From_AnimationGraphNodeDefinition_To_GraphTargetInfoNode",
    "To_AnimationGraphNodeDefinition_From_GraphTargetInfoNode",
    "CTargetInfoNode_Definition_Add",
    "CTargetInfoNode_Definition_SetInfoType",
    "Get__CTargetInfoNode_Definition_m_inputValueNodeIdx",
    "Set__CTargetInfoNode_Definition_m_inputValueNodeIdx",
    "Get__CTargetInfoNode_Definition_m_relativeToNodeIdx",
    "Set__CTargetInfoNode_Definition_m_relativeToNodeIdx",
    "Get__CTargetInfoNode_Definition_m_isWorldSpaceTarget",
    "Set__CTargetInfoNode_Definition_m_isWorldSpaceTarget",
    "From_AnimationGraphNodeDefinition_To_GraphTargetOffsetNode",
    "To_AnimationGraphNodeDefinition_From_GraphTargetOffsetNode",
    "CTrgtffstNd_Definition_Add",
    "Get__CTrgtffstNd_Definition_m_inputValueNodeIdx",
    "Set__CTrgtffstNd_Definition_m_inputValueNodeIdx",
    "Get__CTrgtffstNd_Definition_m_isBoneSpaceOffset",
    "Set__CTrgtffstNd_Definition_m_isBoneSpaceOffset",
    "Get__CTrgtffstNd_Definition_m_followTargetRotation",
    "Set__CTrgtffstNd_Definition_m_followTargetRotation",
    "Get__CTrgtffstNd_Definition_m_rotationOffset",
    "Set__CTrgtffstNd_Definition_m_rotationOffset",
    "Get__CTrgtffstNd_Definition_m_translationOffset",
    "Set__CTrgtffstNd_Definition_m_translationOffset",
    "Get__CTrgtffstNd_Definition_m_translationOffsetNodeIdx",
    "Set__CTrgtffstNd_Definition_m_translationOffsetNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphTargetPointNode",
    "To_AnimationGraphNodeDefinition_From_GraphTargetPointNode",
    "CTargetPointNode_Definition_Add",
    "Get__CTargetPointNode_Definition_m_inputValueNodeIdx",
    "Set__CTargetPointNode_Definition_m_inputValueNodeIdx",
    "Get__CTargetPointNode_Definition_m_isWorldSpaceTarget",
    "Set__CTargetPointNode_Definition_m_isWorldSpaceTarget",
    "From_AnimationGraphNodeDefinition_To_GraphTargetSelectorNode",
    "To_AnimationGraphNodeDefinition_From_GraphTargetSelectorNode",
    "CTrgtSlctrNd_Definition_Add",
    "CTrgtSlctrNd_Definition_SetAlignmentBoneID",
    "CTrgtSlctrNd_Definition_GetOptionNodeIndices",
    "Get__CTrgtSlctrNd_Definition_m_ignoreInvalidOptions",
    "Set__CTrgtSlctrNd_Definition_m_ignoreInvalidOptions",
    "Get__CTrgtSlctrNd_Definition_m_isWorldSpaceTarget",
    "Set__CTrgtSlctrNd_Definition_m_isWorldSpaceTarget",
    "Get__CTrgtSlctrNd_Definition_m_orientationScoreWeight",
    "Set__CTrgtSlctrNd_Definition_m_orientationScoreWeight",
    "Get__CTrgtSlctrNd_Definition_m_parameterNodeIdx",
    "Set__CTrgtSlctrNd_Definition_m_parameterNodeIdx",
    "Get__CTrgtSlctrNd_Definition_m_positionScoreWeight",
    "Set__CTrgtSlctrNd_Definition_m_positionScoreWeight",
    "From_AnimationGraphNodeDefinition_To_GraphTargetWarpNode",
    "To_AnimationGraphNodeDefinition_From_GraphTargetWarpNode",
    "CTargetWarpNode_Definition_Add",
    "CTargetWarpNode_Definition_SetAlignmentBoneID",
    "CTargetWarpNode_Definition_SetSamplingMode",
    "CTargetWarpNode_Definition_SetTargetUpdateRule",
    "Get__CTargetWarpNode_Definition_m_alignWithTargetAtLastWarpEvent",
    "Set__CTargetWarpNode_Definition_m_alignWithTargetAtLastWarpEvent",
    "Get__CTargetWarpNode_Definition_m_allowTargetUpdate",
    "Set__CTargetWarpNode_Definition_m_allowTargetUpdate",
    "Get__CTargetWarpNode_Definition_m_clipReferenceNodeIdx",
    "Set__CTargetWarpNode_Definition_m_clipReferenceNodeIdx",
    "Get__CTargetWarpNode_Definition_m_lerpFallbackDistanceThreshold",
    "Set__CTargetWarpNode_Definition_m_lerpFallbackDistanceThreshold",
    "Get__CTargetWarpNode_Definition_m_maxTangentLength",
    "Set__CTargetWarpNode_Definition_m_maxTangentLength",
    "Get__CTargetWarpNode_Definition_m_samplingPositionErrorThresholdSq",
    "Set__CTargetWarpNode_Definition_m_samplingPositionErrorThresholdSq",
    "Get__CTargetWarpNode_Definition_m_targetUpdateAngleThresholdRadians",
    "Set__CTargetWarpNode_Definition_m_targetUpdateAngleThresholdRadians",
    "Get__CTargetWarpNode_Definition_m_targetUpdateDistanceThreshold",
    "Set__CTargetWarpNode_Definition_m_targetUpdateDistanceThreshold",
    "Get__CTargetWarpNode_Definition_m_targetValueNodeIdx",
    "Set__CTargetWarpNode_Definition_m_targetValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphTimeConditionNode",
    "To_AnimationGraphNodeDefinition_From_GraphTimeConditionNode",
    "CTmCndtnNd_Definition_Add",
    "CTmCndtnNd_Definition_SetOperator",
    "CTmCndtnNd_Definition_SetType",
    "Get__CTmCndtnNd_Definition_m_comparand",
    "Set__CTmCndtnNd_Definition_m_comparand",
    "Get__CTmCndtnNd_Definition_m_inputValueNodeIdx",
    "Set__CTmCndtnNd_Definition_m_inputValueNodeIdx",
    "Get__CTmCndtnNd_Definition_m_sourceStateNodeIdx",
    "Set__CTmCndtnNd_Definition_m_sourceStateNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphTimeControlledClipNode",
    "To_AnimationGraphNodeDefinition_From_GraphTimeControlledClipNode",
    "CTmCntrlldClpNd_Definition_Add",
    "CTmCntrlldClpNd_Definition_GetGraphEvents",
    "Get__CTmCntrlldClpNd_Definition_m_dataSlotIdx",
    "Set__CTmCntrlldClpNd_Definition_m_dataSlotIdx",
    "Get__CTmCntrlldClpNd_Definition_m_playInReverseValueNodeIdx",
    "Set__CTmCntrlldClpNd_Definition_m_playInReverseValueNodeIdx",
    "Get__CTmCntrlldClpNd_Definition_m_sampleRootMotion",
    "Set__CTmCntrlldClpNd_Definition_m_sampleRootMotion",
    "Get__CTmCntrlldClpNd_Definition_m_timeValueNodeIdx",
    "Set__CTmCntrlldClpNd_Definition_m_timeValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphTransitionEventConditionNode",
    "To_AnimationGraphNodeDefinition_From_GraphTransitionEventConditionNode",
    "CTrnstnvntCndtnN_Definition_Add",
    "CTrnstnvntCndtnN_Definition_SetRequireRuleID",
    "CTrnstnvntCndtnN_Definition_SetRuleCondition",
    "CTrnstnvntCndtnN_Definition_SetRules",
    "Get__CTrnstnvntCndtnN_Definition_m_sourceStateNodeIdx",
    "Set__CTrnstnvntCndtnN_Definition_m_sourceStateNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphTransitionNode",
    "To_AnimationGraphNodeDefinition_From_GraphTransitionNode",
    "CTransitionNode_Definition_Add",
    "CTransitionNode_Definition_SetBlendWeightEasingOp",
    "CTransitionNode_Definition_SetRootMotionBlend",
    "Get__CTransitionNode_Definition_m_boneMaskBlendInTimePercentage",
    "Set__CTransitionNode_Definition_m_boneMaskBlendInTimePercentage",
    "Get__CTransitionNode_Definition_m_duration",
    "Set__CTransitionNode_Definition_m_duration",
    "Get__CTransitionNode_Definition_m_durationOverrideNodeIdx",
    "Set__CTransitionNode_Definition_m_durationOverrideNodeIdx",
    "Get__CTransitionNode_Definition_m_startBoneMaskNodeIdx",
    "Set__CTransitionNode_Definition_m_startBoneMaskNodeIdx",
    "Get__CTransitionNode_Definition_m_targetStateNodeIdx",
    "Set__CTransitionNode_Definition_m_targetStateNodeIdx",
    "Get__CTransitionNode_Definition_m_targetSyncIDNodeIdx",
    "Set__CTransitionNode_Definition_m_targetSyncIDNodeIdx",
    "Get__CTransitionNode_Definition_m_timeOffset",
    "Set__CTransitionNode_Definition_m_timeOffset",
    "Get__CTransitionNode_Definition_m_timeOffsetOverrideNodeIdx",
    "Set__CTransitionNode_Definition_m_timeOffsetOverrideNodeIdx",
    "Get__CTransitionNode_Definition_m_transitionOptions",
    "Set__CTransitionNode_Definition_m_transitionOptions",
    "From_AnimationGraphNodeDefinition_To_GraphTwoBoneIKNode",
    "To_AnimationGraphNodeDefinition_From_GraphTwoBoneIKNode",
    "CTwoBoneIKNode_Definition_Add",
    "CTwoBoneIKNode_Definition_SetBlendMode",
    "CTwoBoneIKNode_Definition_SetSwivelMode",
    "CTwoBoneIKNode_Definition_SetEffectorBoneID",
    "Get__CTwoBoneIKNode_Definition_m_blendTime",
    "Set__CTwoBoneIKNode_Definition_m_blendTime",
    "Get__CTwoBoneIKNode_Definition_m_chainRotationWeight",
    "Set__CTwoBoneIKNode_Definition_m_chainRotationWeight",
    "Get__CTwoBoneIKNode_Definition_m_poleTargetNodeIdx",
    "Set__CTwoBoneIKNode_Definition_m_poleTargetNodeIdx",
    "Get__CTwoBoneIKNode_Definition_m_swivelOffset",
    "Set__CTwoBoneIKNode_Definition_m_swivelOffset",
    "Get__CTwoBoneIKNode_Definition_m_childNodeIdx",
    "Set__CTwoBoneIKNode_Definition_m_childNodeIdx",
    "Get__CTwoBoneIKNode_Definition_m_effectorTargetNodeIdx",
    "Set__CTwoBoneIKNode_Definition_m_effectorTargetNodeIdx",
    "Get__CTwoBoneIKNode_Definition_m_enableNodeIdx",
    "Set__CTwoBoneIKNode_Definition_m_enableNodeIdx",
    "Get__CTwoBoneIKNode_Definition_m_isTargetInWorldSpace",
    "Set__CTwoBoneIKNode_Definition_m_isTargetInWorldSpace",
    "Get__CTwoBoneIKNode_Definition_m_weightNodeIdx",
    "Set__CTwoBoneIKNode_Definition_m_weightNodeIdx",
    "CUtlBuffer_Create",
    "CUtlBuffer_Dispose",
    "CUtlBuffer_Base",
    "CUtlBuffer_TellMaxPut",
    "CUtlSymbolTable_AddString",
    "CtlVctrCGrphvntC_Condition_Add",
    "CtlVctrCLyrBlndN_LayerDefinition_Add",
    "CtlVctrCPrmtrzdB_BlendRange_Add",
    "CtlVctrCSttMchnN_StateDefinition_Add",
    "CtlVctrCSttMchnN_TrnstnDfntn_Add",
    "CtlVctrCSttNd_TimedEvent_Add",
    "CtlVctrCtlStrng_DeleteThis",
    "CtlVctrCtlStrng_Create",
    "CtlVctrCtlStrng_Count",
    "CtlVctrCtlStrng_SetCount",
    "CtlVctrCtlStrng_Element",
    "CtlVctrFltCrv_t_Point_Add",
    "CtlVctrMshTrctpt_DeleteThis",
    "CtlVctrMshTrctpt_Create",
    "CtlVctrMshTrctpt_Count",
    "CtlVctrMshTrctpt_Element",
    "CtlVctrPhyscsTrc_Result_DeleteThis",
    "CtlVctrPhyscsTrc_Result_Create",
    "CtlVctrPhyscsTrc_Result_Count",
    "CtlVctrPhyscsTrc_Result_Element",
    "CtlVctrPhyscsTrc_Result_RemoveAll",
    "CtlVctrStrngD_Add",
    "CtlVctrVctr2D_Add",
    "CtlVctrVctr_DeleteThis",
    "CtlVctrVctr_Create",
    "CtlVctrVctr_Count",
    "CtlVctrVctr_SetCount",
    "CtlVctrVctr_Element",
    "CtlVctrVctr_Base",
    "CtlVctrflt_DeleteThis",
    "CtlVctrflt_Create",
    "CtlVctrflt_Count",
    "CtlVctrflt_SetCount",
    "CtlVctrflt_Element",
    "CtlVctrflt_Add",
    "CtlVctrnt16_Add",
    "CtlVctrnt32_DeleteThis",
    "CtlVctrnt32_Create",
    "CtlVctrnt32_Count",
    "CtlVctrnt32_SetCount",
    "CtlVctrnt32_Element",
    "CtlVctrnt32_Base",
    "CtlVctrnt8_Add",
    "From_AnimationGraphNodeDefinition_To_GraphVectorCreateNode",
    "To_AnimationGraphNodeDefinition_From_GraphVectorCreateNode",
    "CVctrCrtNd_Definition_Add",
    "Get__CVctrCrtNd_Definition_m_inputValueXNodeIdx",
    "Set__CVctrCrtNd_Definition_m_inputValueXNodeIdx",
    "Get__CVctrCrtNd_Definition_m_inputValueYNodeIdx",
    "Set__CVctrCrtNd_Definition_m_inputValueYNodeIdx",
    "Get__CVctrCrtNd_Definition_m_inputValueZNodeIdx",
    "Set__CVctrCrtNd_Definition_m_inputValueZNodeIdx",
    "Get__CVctrCrtNd_Definition_m_inputVectorValueNodeIdx",
    "Set__CVctrCrtNd_Definition_m_inputVectorValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphVectorInfoNode",
    "To_AnimationGraphNodeDefinition_From_GraphVectorInfoNode",
    "CVectorInfoNode_Definition_Add",
    "CVectorInfoNode_Definition_SetDesiredInfo",
    "Get__CVectorInfoNode_Definition_m_inputValueNodeIdx",
    "Set__CVectorInfoNode_Definition_m_inputValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphVectorNegateNode",
    "To_AnimationGraphNodeDefinition_From_GraphVectorNegateNode",
    "CVctrNgtNd_Definition_Add",
    "Get__CVctrNgtNd_Definition_m_inputValueNodeIdx",
    "Set__CVctrNgtNd_Definition_m_inputValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphVelocityBasedSpeedScaleNode",
    "To_AnimationGraphNodeDefinition_From_GraphVelocityBasedSpeedScaleNode",
    "CVlctyBsdSpdSclN_Definition_Add",
    "Get__CVlctyBsdSpdSclN_Definition_m_childNodeIdx",
    "Set__CVlctyBsdSpdSclN_Definition_m_childNodeIdx",
    "Get__CVlctyBsdSpdSclN_Definition_m_defaultInputValue",
    "Set__CVlctyBsdSpdSclN_Definition_m_defaultInputValue",
    "Get__CVlctyBsdSpdSclN_Definition_m_inputValueNodeIdx",
    "Set__CVlctyBsdSpdSclN_Definition_m_inputValueNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphVelocityBlendNode",
    "To_AnimationGraphNodeDefinition_From_GraphVelocityBlendNode",
    "CVlctyBlndNd_Definition_Add",
    "CVlctyBlndNd_Definition_GetSourceNodeIndices",
    "Get__CVlctyBlndNd_Definition_m_parameterValueNodeIdx",
    "Set__CVlctyBlndNd_Definition_m_parameterValueNodeIdx",
    "CVideoPlayer_Create",
    "CVideoPlayer_Destroy",
    "CVideoPlayer_Play",
    "CVideoPlayer_Resume",
    "CVideoPlayer_Stop",
    "CVideoPlayer_Pause",
    "CVideoPlayer_Seek",
    "CVideoPlayer_GetRepeat",
    "CVideoPlayer_SetRepeat",
    "CVideoPlayer_GetDuration",
    "CVideoPlayer_GetPlaybackTime",
    "CVideoPlayer_HasAudioStream",
    "CVideoPlayer_Update",
    "CVideoPlayer_IsPaused",
    "CVideoPlayer_IsMuted",
    "CVideoPlayer_SetMuted",
    "CVideoPlayer_GetWidth",
    "CVideoPlayer_GetHeight",
    "CVideoPlayer_SetVideoOnly",
    "CVideoPlayer_GetMetadata",
    "CVideoPlayer_GetSpectrum",
    "CVideoPlayer_GetAmplitude",
    "CVideoPlayer_GetVideoDecodeSeconds",
    "CVideoPlayer_GetAudioDecodeSeconds",
    "CVideoPlayer_GetDecodedFrameCount",
    "CVideoPlayer_GetPacketQueueDepth",
    "CVideoPlayer_GetFrameQueueDepth",
    "CVideoPlayer_ReadAudio",
    "CVideoRecorder_Create",
    "CVideoRecorder_Destroy",
    "CVideoRecorder_Stop",
    "CVideoRecorder_ReadyForVideoFrame",
    "CVideoRecorder_AddVideoFrame",
    "CVideoRecorder_AddAudioSamples",
    "CVideoRecorder_Initialize",
    "From_AnimationGraphNodeDefinition_To_GraphVirtualParameterBoneMaskNode",
    "To_AnimationGraphNodeDefinition_From_GraphVirtualParameterBoneMaskNode",
    "CVrtlPrmtrBnMskN_Definition_Add",
    "Get__CVrtlPrmtrBnMskN_Definition_m_childNodeIdx",
    "Set__CVrtlPrmtrBnMskN_Definition_m_childNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphVirtualParameterBoolNode",
    "To_AnimationGraphNodeDefinition_From_GraphVirtualParameterBoolNode",
    "CVrtlPrmtrBlNd_Definition_Add",
    "Get__CVrtlPrmtrBlNd_Definition_m_childNodeIdx",
    "Set__CVrtlPrmtrBlNd_Definition_m_childNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphVirtualParameterFloatNode",
    "To_AnimationGraphNodeDefinition_From_GraphVirtualParameterFloatNode",
    "CVrtlPrmtrFltNd_Definition_Add",
    "Get__CVrtlPrmtrFltNd_Definition_m_childNodeIdx",
    "Set__CVrtlPrmtrFltNd_Definition_m_childNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphVirtualParameterIDNode",
    "To_AnimationGraphNodeDefinition_From_GraphVirtualParameterIDNode",
    "CVrtlPrmtrDNd_Definition_Add",
    "Get__CVrtlPrmtrDNd_Definition_m_childNodeIdx",
    "Set__CVrtlPrmtrDNd_Definition_m_childNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphVirtualParameterTargetNode",
    "To_AnimationGraphNodeDefinition_From_GraphVirtualParameterTargetNode",
    "CVrtlPrmtrTrgtNd_Definition_Add",
    "Get__CVrtlPrmtrTrgtNd_Definition_m_childNodeIdx",
    "Set__CVrtlPrmtrTrgtNd_Definition_m_childNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphVirtualParameterVectorNode",
    "To_AnimationGraphNodeDefinition_From_GraphVirtualParameterVectorNode",
    "CVrtlPrmtrVctrNd_Definition_Add",
    "Get__CVrtlPrmtrVctrNd_Definition_m_childNodeIdx",
    "Set__CVrtlPrmtrVctrNd_Definition_m_childNodeIdx",
    "From_AnimationGraphNodeDefinition_To_GraphZeroPoseNode",
    "To_AnimationGraphNodeDefinition_From_GraphZeroPoseNode",
    "CZeroPoseNode_Definition_Add",
    "ConCommand_GetName",
    "ConCommand_GetHelpText",
    "ConCommand_GetFlags",
    "ConCommand_Run",
    "ConVar_GetName",
    "ConVar_GetHelpText",
    "ConVar_SetValue",
    "ConVar_SetValue_1",
    "ConVar_SetValue_2",
    "ConVar_GetString",
    "ConVar_GetInt",
    "ConVar_Revert",
    "ConVar_HasMin",
    "ConVar_HasMax",
    "ConVar_GetMinValue",
    "ConVar_GetMaxValue",
    "ConVar_GetDefault",
    "ConVar_GetFlags",
    "DspInstance_Create",
    "DspInstance_Dispose",
    "DspInstance_ProcessChannel",
    "EngineGlue_JsonToKeyValues3",
    "EngineGlue_KeyValuesToJson",
    "EngineGlue_KeyValues3ToJson",
    "EngineGlue_LoadKeyValues3",
    "EngineGlue_GetStringToken",
    "EngineGlue_GetStringTokenValue",
    "EngineGlue_AddSearchPath",
    "EngineGlue_AddPrefixedSearchPath",
    "EngineGlue_MarkPathIDByRequestOnly",
    "EngineGlue_RemoveSearchPath",
    "EngineGlue_MountWorldVPK",
    "EngineGlue_UnmountWorldVPK",
    "EngineGlue_ApproximateProcessMemoryUsage",
    "EngineGlue_ReadCompiledResourceFileJson",
    "EngineGlue_ReadCompiledResourceFileBlock",
    "EngineGlue_ReadCompiledResourceFileJsonFromFilesystem",
    "EngineGlue_SetEngineLoggingVerbose",
    "EngineGlue_GetLegacyShaderSource",
    "ErrorReports_Init",
    "ErrorReports_SetManagedStackWriter",
    "ErrorReports_SetTag",
    "ErrorReports_SetFingerprint",
    "ErrorReports_Breadcrumb",
    "ErrorReports_UpdateGpu",
    "ErrorReports_CaptureEvent",
    "ErrorReports_Dsn",
    "ErrorReports_Flush",
    "ErrorReports_GraphicsCrashContext",
    "ErrorReports_PipelineLayoutCreates",
    "ErrorReports_Shutdown",
    "FloatBitMap_t_Create",
    "FloatBitMap_t_Create_1",
    "FloatBitMap_t_Delete",
    "FloatBitMap_t_LoadFromFile",
    "FloatBitMap_t_LoadFromPFM",
    "FloatBitMap_t_LoadFromPNG",
    "FloatBitMap_t_LoadFromJPG",
    "FloatBitMap_t_LoadFromEXR",
    "FloatBitMap_t_LoadFromBuffer",
    "FloatBitMap_t_Init",
    "FloatBitMap_t_Shutdown",
    "FloatBitMap_t_SetChannel",
    "FloatBitMap_t_Rotate90DegreesCW",
    "FloatBitMap_t_Rotate90DegreesCCW",
    "FloatBitMap_t_Rotate180Degrees",
    "FloatBitMap_t_MirrorHorizontally",
    "FloatBitMap_t_MirrorVertically",
    "FloatBitMap_t_WriteTGAFile",
    "FloatBitMap_t_WritePFM",
    "FloatBitMap_t_WriteEXR",
    "FloatBitMap_t_LoadFromInMemoryEXR",
    "FloatBitMap_t_LoadFromInMemoryPFM",
    "FloatBitMap_t_LoadFromInMemoryTGA",
    "FloatBitMap_t_Pixel",
    "FloatBitMap_t_PixelWrapped",
    "FloatBitMap_t_PixelClamped",
    "FloatBitMap_t_Alpha",
    "FloatBitMap_t_RGBPixelAsVector",
    "FloatBitMap_t_Width",
    "FloatBitMap_t_Height",
    "FloatBitMap_t_Depth",
    "FloatBitMap_t_Resize2D",
    "FloatBitMap_t_WriteToBuffer",
    "FloatCurve_t_GetPoints",
    "Get__FloatCurve_t_Point_m_inTangent",
    "Set__FloatCurve_t_Point_m_inTangent",
    "Get__FloatCurve_t_Point_m_outTangent",
    "Set__FloatCurve_t_Point_m_outTangent",
    "Get__FloatCurve_t_Point_m_parameter",
    "Set__FloatCurve_t_Point_m_parameter",
    "Get__FloatCurve_t_Point_m_value",
    "Set__FloatCurve_t_Point_m_value",
    "Get__FloatRange_t_m_begin",
    "Set__FloatRange_t_m_begin",
    "Get__FloatRange_t_m_end",
    "Set__FloatRange_t_m_end",
    "GameWindowGlue_FromNativeHandle",
    "GameWindowGlue_Attach",
    "GameWindowGlue_Detach",
    "GameWindowGlue_SetRenderTarget",
    "Glue_Resources_IsAnonymousResource",
    "Glue_Resources_GetMaterial",
    "Glue_Resources_LoadTexture",
    "Glue_Resources_GetMaterialTexture",
    "Glue_Resources_GetMaterialTextureName",
    "Glue_Resources_GetAttributeTexture",
    "Glue_Resources_IsTextureWebStreamingActive",
    "Glue_Resources_HasTextureWebStreamingRequests",
    "Glue_Resources_PrefetchTextureWebStreaming",
    "Glue_Resources_CancelTextureWebStreamingPrefetch",
    "Glue_Resources_SetTextureWebStreamingState",
    "Glue_Resources_GetModel",
    "Glue_Resources_GetModelResourceName",
    "Glue_Resources_IsModelProcedural",
    "Glue_Resources_GetPhysics",
    "Glue_Resources_GetAnimationGraph",
    "Glue_Resources_GetAnimGraph2",
    "Glue_Resources_CreateCompiledAnimGraph2",
    "Glue_Resources_CreateBuiltAnimGraph2",
    "Glue_Resources_GetAnimSkeleton",
    "Glue_Resources_GetAnimClip",
    "IAnimParameter_GetName",
    "IAnimParameter_GetParameterType",
    "IAnimParameter_GetDefaultValue",
    "IAnimParameter_GetMinValue",
    "IAnimParameter_GetMaxValue",
    "IAnimParameter_GetNumOptionNames",
    "IAnimParameter_GetOptionName",
    "nmPrmtrnstnc_GetName",
    "nmPrmtrnstnc_GetValue",
    "nmPrmtrnstnc_GetParameterType",
    "nmPrmtrnstnc_IsAutoReset",
    "nmPrmtrnstnc_SetValue",
    "nmPrmtrLst_Count",
    "nmPrmtrLst_GetParameter",
    "nmPrmtrLst_GetParameter_1",
    "IAnimationGraph_DestroyStrongHandle",
    "IAnimationGraph_IsStrongHandleValid",
    "IAnimationGraph_IsError",
    "IAnimationGraph_IsStrongHandleLoaded",
    "IAnimationGraph_CopyStrongHandle",
    "IAnimationGraph_GetBindingPtr",
    "IAnimationGraph_GetGuid",
    "IAnimationGraph_GetResourceName",
    "IAnimationGraph_GetParameterList",
    "IMaterial2_DestroyStrongHandle",
    "IMaterial2_IsStrongHandleValid",
    "IMaterial2_IsError",
    "IMaterial2_IsStrongHandleLoaded",
    "IMaterial2_CopyStrongHandle",
    "IMaterial2_GetBindingPtr",
    "IMaterial2_GetGuid",
    "IMaterial2_GetName",
    "IMaterial2_GetRenderAttributes",
    "IMaterial2_GetBoolAttributeOrDefault",
    "IMaterial2_GetIntAttributeOrDefault",
    "IMaterial2_GetFloatAttributeOrDefault",
    "IMaterial2_GetStringAttribute",
    "IMaterial2_GetVertexInputSemantics",
    "IMaterial2_HasParam",
    "IMaterial2_Set",
    "IMaterial2_GetString",
    "IMaterial2_Set_1",
    "IMaterial2_GetVector4",
    "IMaterial2_SetEdited",
    "IMaterial2_ReloadStaticCombos",
    "IMaterial2_GetPhysicsSurfaceProperties",
    "Physggrgtnstnc_WakeUp",
    "Physggrgtnstnc_PutToSleep",
    "Physggrgtnstnc_IsAsleep",
    "Physggrgtnstnc_SetVelocity",
    "Physggrgtnstnc_AddVelocity",
    "Physggrgtnstnc_SetAngularVelocity",
    "Physggrgtnstnc_AddAngularVelocity",
    "Physggrgtnstnc_GetBodyCount",
    "Physggrgtnstnc_GetBodyHandle",
    "Physggrgtnstnc_GetBodyName",
    "Physggrgtnstnc_GetBodyNameHash",
    "Physggrgtnstnc_GetBodyByNameHash",
    "Physggrgtnstnc_GetBodyIndex",
    "Physggrgtnstnc_FindBodyByName",
    "Physggrgtnstnc_GetJointCount",
    "Physggrgtnstnc_GetJointHandle",
    "Physggrgtnstnc_RemoveJoint",
    "Physggrgtnstnc_GetOrigin",
    "Physggrgtnstnc_GetMassCenter",
    "Physggrgtnstnc_SetSurfaceProperties",
    "Physggrgtnstnc_GetTotalMass",
    "Physggrgtnstnc_SetTotalMass",
    "Physggrgtnstnc_SetLinearDamping",
    "Physggrgtnstnc_SetAngularDamping",
    "Physggrgtnstnc_GetWorld",
    "PhysSrfcPrprtyCn_GetSurfacePropCount",
    "PhysSrfcPrprtyCn_GetSurfaceProperty",
    "PhysSrfcPrprtyCn_AddProperty",
    "IPhysicsBody_GetWorld",
    "IPhysicsBody_SetGravityScale",
    "IPhysicsBody_GetGravityScale",
    "IPhysicsBody_IsGravityEnabled",
    "IPhysicsBody_EnableGravity",
    "IPhysicsBody_SetMass",
    "IPhysicsBody_GetMass",
    "IPhysicsBody_GetMassCenter",
    "IPhysicsBody_GetLocalMassCenter",
    "IPhysicsBody_SetLocalMassCenter",
    "IPhysicsBody_SetOverrideMassCenter",
    "IPhysicsBody_GetOverrideMassCenter",
    "IPhysicsBody_SetPosition",
    "IPhysicsBody_GetPosition",
    "IPhysicsBody_SetOrientation",
    "IPhysicsBody_GetOrientation",
    "IPhysicsBody_SetTransform",
    "IPhysicsBody_GetTransform",
    "IPhysicsBody_SetLinearVelocity",
    "IPhysicsBody_GetLinearVelocity",
    "IPhysicsBody_GetVelocityAtPoint",
    "IPhysicsBody_AddLinearVelocity",
    "IPhysicsBody_SetAngularVelocity",
    "IPhysicsBody_GetAngularVelocity",
    "IPhysicsBody_Wake",
    "IPhysicsBody_Sleep",
    "IPhysicsBody_IsSleeping",
    "IPhysicsBody_EnableAutoSleeping",
    "IPhysicsBody_DisableAutoSleeping",
    "IPhysicsBody_SetSleepThreshold",
    "IPhysicsBody_GetSleepThreshold",
    "IPhysicsBody_EnableTouchEvents",
    "IPhysicsBody_DisableTouchEvents",
    "IPhysicsBody_IsTouchEventEnabled",
    "IPhysicsBody_GetType",
    "IPhysicsBody_SetType",
    "IPhysicsBody_GetShapeCount",
    "IPhysicsBody_GetShape",
    "IPhysicsBody_AddSphereShape",
    "IPhysicsBody_AddCapsuleShape",
    "IPhysicsBody_AddBoxShape",
    "IPhysicsBody_AddHullShape",
    "IPhysicsBody_AddHullShape_1",
    "IPhysicsBody_AddHullShape_2",
    "IPhysicsBody_AddMeshShape",
    "IPhysicsBody_AddMeshShape_1",
    "IPhysicsBody_AddHeightFieldShape",
    "IPhysicsBody_AddCookedHeightFieldShape",
    "IPhysicsBody_RemoveShape",
    "IPhysicsBody_PurgeShapes",
    "IPhysicsBody_ApplyLinearImpulse",
    "IPhysicsBody_ApplyLinearImpulseAtWorldSpace",
    "IPhysicsBody_ApplyAngularImpulse",
    "IPhysicsBody_ApplyForce",
    "IPhysicsBody_ApplyForceAt",
    "IPhysicsBody_ApplyTorque",
    "IPhysicsBody_ClearForces",
    "IPhysicsBody_ClearTorque",
    "IPhysicsBody_Enable",
    "IPhysicsBody_Disable",
    "IPhysicsBody_IsEnabled",
    "IPhysicsBody_BuildMass",
    "IPhysicsBody_SetMassUpdatesDeferred",
    "IPhysicsBody_SetLinearDamping",
    "IPhysicsBody_GetLinearDamping",
    "IPhysicsBody_SetAngularDamping",
    "IPhysicsBody_GetAngularDamping",
    "IPhysicsBody_BuildBounds",
    "IPhysicsBody_GetDensity",
    "IPhysicsBody_GetClosestPoint",
    "IPhysicsBody_SetMaterialIndex",
    "IPhysicsBody_GetAggregate",
    "IPhysicsBody_SetTargetTransform",
    "IPhysicsBody_CheckOverlap",
    "IPhysicsBody_ComputePenetration",
    "IPhysicsBody_GetScrapeContacts",
    "IPhysicsBody_GetLocalInertiaVector",
    "IPhysicsBody_GetLocalInertiaOrientation",
    "IPhysicsBody_SetLocalInertia",
    "IPhysicsBody_ResetLocalInertia",
    "IPhysicsBody_ManagedObject",
    "IPhysicsBody_SetMotionLocks",
    "IPhysicsBody_IsTouching",
    "IPhysicsBody_IsTouching_1",
    "IPhysicsBody_ResetProxy",
    "IPhysicsBody_SetBullet",
    "IPhysicsBody_ApplyBuoyancyImpulse",
    "IPhysicsBody_ScaleInertia",
    "IPhysicsBody_SetContactRecycling",
    "IPhysicsJoint_GetWorld",
    "IPhysicsJoint_GetBody1",
    "IPhysicsJoint_GetBody2",
    "IPhysicsJoint_GetLocalFrameA",
    "IPhysicsJoint_GetLocalFrameB",
    "IPhysicsJoint_SetLocalFrameA",
    "IPhysicsJoint_SetLocalFrameB",
    "IPhysicsJoint_SetEnableCollision",
    "IPhysicsJoint_IsCollisionEnabled",
    "IPhysicsJoint_GetType",
    "IPhysicsJoint_SetLinearSpring",
    "IPhysicsJoint_GetLinearSpring",
    "IPhysicsJoint_SetAngularSpring",
    "IPhysicsJoint_GetAngularSpring",
    "IPhysicsJoint_SetAngularMotor",
    "IPhysicsJoint_SetLinearMotor",
    "IPhysicsJoint_SetMinLength",
    "IPhysicsJoint_GetMinLength",
    "IPhysicsJoint_SetMaxLength",
    "IPhysicsJoint_GetMaxLength",
    "IPhysicsJoint_SetMinForce",
    "IPhysicsJoint_GetMinForce",
    "IPhysicsJoint_SetMaxForce",
    "IPhysicsJoint_GetMaxForce",
    "IPhysicsJoint_SetFriction",
    "IPhysicsJoint_SetSwingLimit",
    "IPhysicsJoint_SetSwingLimitEnabled",
    "IPhysicsJoint_SetTwistLimits",
    "IPhysicsJoint_SetTwistLimitEnabled",
    "IPhysicsJoint_SetLinearLimits",
    "IPhysicsJoint_SetLinearLimitEnabled",
    "IPhysicsJoint_GetAngle",
    "IPhysicsJoint_GetLinearImpulse",
    "IPhysicsJoint_GetAngularImpulse",
    "IPhysicsJoint_GetMaxLinearImpulse",
    "IPhysicsJoint_GetMaxAngularImpulse",
    "IPhysicsJoint_SetMaxLinearImpulse",
    "IPhysicsJoint_SetMaxAngularImpulse",
    "IPhysicsJoint_SetMotorVelocity",
    "IPhysicsJoint_SetTargetRotation",
    "IPhysicsJoint_Motor_SetLinearVelocity",
    "IPhysicsJoint_Motor_SetAngularVelocity",
    "IPhysicsJoint_Motor_SetMaxVelocityForce",
    "IPhysicsJoint_Motor_SetMaxVelocityTorque",
    "IPhysicsJoint_Motor_SetLinearHertz",
    "IPhysicsJoint_Motor_SetLinearDampingRatio",
    "IPhysicsJoint_Motor_SetAngularHertz",
    "IPhysicsJoint_Motor_SetAngularDampingRatio",
    "IPhysicsJoint_Motor_SetMaxSpringForce",
    "IPhysicsJoint_Motor_SetMaxSpringTorque",
    "IPhysicsJoint_Motor_GetLinearVelocity",
    "IPhysicsJoint_Motor_GetAngularVelocity",
    "IPhysicsJoint_Motor_GetMaxVelocityForce",
    "IPhysicsJoint_Motor_GetMaxVelocityTorque",
    "IPhysicsJoint_Motor_GetLinearHertz",
    "IPhysicsJoint_Motor_GetLinearDampingRatio",
    "IPhysicsJoint_Motor_GetAngularHertz",
    "IPhysicsJoint_Motor_GetAngularDampingRatio",
    "IPhysicsJoint_Motor_GetMaxSpringForce",
    "IPhysicsJoint_Motor_GetMaxSpringTorque",
    "IPhysicsJoint_Wheel_EnableSuspension",
    "IPhysicsJoint_Wheel_IsSuspensionEnabled",
    "IPhysicsJoint_Wheel_SetSuspensionHertz",
    "IPhysicsJoint_Wheel_GetSuspensionHertz",
    "IPhysicsJoint_Wheel_SetSuspensionDampingRatio",
    "IPhysicsJoint_Wheel_GetSuspensionDampingRatio",
    "IPhysicsJoint_Wheel_EnableSuspensionLimit",
    "IPhysicsJoint_Wheel_IsSuspensionLimitEnabled",
    "IPhysicsJoint_Wheel_GetLowerSuspensionLimit",
    "IPhysicsJoint_Wheel_GetUpperSuspensionLimit",
    "IPhysicsJoint_Wheel_SetSuspensionLimits",
    "IPhysicsJoint_Wheel_EnableSpinMotor",
    "IPhysicsJoint_Wheel_IsSpinMotorEnabled",
    "IPhysicsJoint_Wheel_SetSpinMotorSpeed",
    "IPhysicsJoint_Wheel_GetSpinMotorSpeed",
    "IPhysicsJoint_Wheel_SetMaxSpinTorque",
    "IPhysicsJoint_Wheel_GetMaxSpinTorque",
    "IPhysicsJoint_Wheel_EnableSteering",
    "IPhysicsJoint_Wheel_IsSteeringEnabled",
    "IPhysicsJoint_Wheel_SetSteeringHertz",
    "IPhysicsJoint_Wheel_GetSteeringHertz",
    "IPhysicsJoint_Wheel_SetSteeringDampingRatio",
    "IPhysicsJoint_Wheel_GetSteeringDampingRatio",
    "IPhysicsJoint_Wheel_SetMaxSteeringTorque",
    "IPhysicsJoint_Wheel_GetMaxSteeringTorque",
    "IPhysicsJoint_Wheel_EnableSteeringLimit",
    "IPhysicsJoint_Wheel_IsSteeringLimitEnabled",
    "IPhysicsJoint_Wheel_GetLowerSteeringLimit",
    "IPhysicsJoint_Wheel_GetUpperSteeringLimit",
    "IPhysicsJoint_Wheel_SetSteeringLimits",
    "IPhysicsJoint_Wheel_SetTargetSteeringAngle",
    "IPhysicsJoint_Wheel_GetTargetSteeringAngle",
    "IPhysicsJoint_Wheel_GetSpinSpeed",
    "IPhysicsJoint_Wheel_GetSpinTorque",
    "IPhysicsJoint_Wheel_GetSteeringAngle",
    "IPhysicsJoint_Wheel_GetSteeringTorque",
    "IPhysicsJoint_Parallel_SetHertz",
    "IPhysicsJoint_Parallel_GetHertz",
    "IPhysicsJoint_Parallel_SetDampingRatio",
    "IPhysicsJoint_Parallel_GetDampingRatio",
    "IPhysicsJoint_Parallel_SetMaxTorque",
    "IPhysicsJoint_Parallel_GetMaxTorque",
    "IPhysicsShape_AddCollisionFunctionMask",
    "IPhysicsShape_RemoveCollisionFunctionMask",
    "IPhysicsShape_GetCollisionFunctionMask",
    "IPhysicsShape_HasTag",
    "IPhysicsShape_AddTag",
    "IPhysicsShape_RemoveTag",
    "IPhysicsShape_ClearTags",
    "IPhysicsShape_GetBody",
    "IPhysicsShape_SetMaterialIndex",
    "IPhysicsShape_SetSurfaceIndex",
    "IPhysicsShape_GetMaterialName",
    "IPhysicsShape_GetType",
    "IPhysicsShape_UpdateMeshShape",
    "IPhysicsShape_UpdateHeightShape",
    "IPhysicsShape_UpdateSphereShape",
    "IPhysicsShape_UpdateCapsuleShape",
    "IPhysicsShape_UpdateHullShape",
    "IPhysicsShape_ManagedObject",
    "IPhysicsShape_SetTrigger",
    "IPhysicsShape_IsTrigger",
    "IPhysicsShape_GetTriangulation",
    "IPhysicsShape_GetTriangulationForNavmesh",
    "IPhysicsShape_GetOutline",
    "IPhysicsShape_AsSphere",
    "IPhysicsShape_AsCapsule",
    "IPhysicsShape_UpdateBoxShape",
    "IPhysicsShape_SetFriction",
    "IPhysicsShape_GetFriction",
    "IPhysicsShape_SetLocalVelocity",
    "IPhysicsShape_GetLocalVelocity",
    "IPhysicsShape_SetElasticity",
    "IPhysicsShape_SetRollingResistance",
    "IPhysicsShape_SetIgnoreTraces",
    "IPhysicsShape_SetHasNoMass",
    "IPhysicsShape_BuildBounds",
    "IPhysicsShape_LocalBounds",
    "IPhysicsShape_IsTouching",
    "IPhysicsShape_ResetProxy",
    "IPhysicsWorld_AddBody",
    "IPhysicsWorld_AddBody_1",
    "IPhysicsWorld_RemoveBody",
    "IPhysicsWorld_GetWorldReferenceBody",
    "IPhysicsWorld_SetWorldReferenceBody",
    "IPhysicsWorld_RemoveJoint",
    "IPhysicsWorld_SetGravity",
    "IPhysicsWorld_GetGravity",
    "IPhysicsWorld_SetSimulation",
    "IPhysicsWorld_GetSimulation",
    "IPhysicsWorld_EnableSleeping",
    "IPhysicsWorld_DisableSleeping",
    "IPhysicsWorld_IsSleepingEnabled",
    "IPhysicsWorld_SetMaximumLinearSpeed",
    "IPhysicsWorld_AddWeldJoint",
    "IPhysicsWorld_AddSpringJoint",
    "IPhysicsWorld_AddRevoluteJoint",
    "IPhysicsWorld_AddPrismaticJoint",
    "IPhysicsWorld_AddSphericalJoint",
    "IPhysicsWorld_AddMotorJoint",
    "IPhysicsWorld_AddWheelJoint",
    "IPhysicsWorld_AddParallelJoint",
    "IPhysicsWorld_AddFilterJoint",
    "IPhysicsWorld_SetCollisionRulesFromJson",
    "IPhysicsWorld_StepSimulation",
    "IPhysicsWorld_ProcessIntersections",
    "IPhysicsWorld_DestroyAggregateInstance",
    "IPhysicsWorld_CreateAggregateInstance",
    "IPhysicsWorld_CreateAggregateInstance_1",
    "IPhysicsWorld_Draw",
    "IPhysicsWorld_ManagedObject",
    "IPhysicsWorld_Query",
    "IPhysicsWorld_Query_1",
    "IPhysicsWorld_Query_2",
    "ImageLoader_GetMemRequired",
    "ImageLoader_GetMemRequired_1",
    "ImageLoader_ConvertImageFormat",
    "KeyValues3_DeleteThis",
    "KeyValues3_Create",
    "KeyValues3_CopyFrom",
    "KeyValues3_IsArray",
    "KeyValues3_IsTable",
    "KeyValues3_GetType",
    "KeyValues3_GetValueBool",
    "KeyValues3_GetValueInt",
    "KeyValues3_GetValueInt64",
    "KeyValues3_GetValueUint64",
    "KeyValues3_GetValueFloat",
    "KeyValues3_GetValueDouble",
    "KeyValues3_GetValueString",
    "KeyValues3_GetValueVector",
    "KeyValues3_GetValueColor",
    "KeyValues3_SetValueBool",
    "KeyValues3_SetValueString",
    "KeyValues3_SetValueResourceString",
    "KeyValues3_SetValueInt",
    "KeyValues3_SetValueFloat",
    "KeyValues3_SetValueInt64",
    "KeyValues3_SetValueUint64",
    "KeyValues3_SetValueDouble",
    "KeyValues3_SetToBinaryBlob",
    "KeyValues3_SetMemberString",
    "KeyValues3_SetMemberInt",
    "KeyValues3_SetMemberFloat",
    "KeyValues3_GetMemberString",
    "KeyValues3_GetMemberInt",
    "KeyValues3_GetMemberFloat",
    "KeyValues3_GetMemberVector",
    "KeyValues3_SetToEmptyArray",
    "KeyValues3_GetArrayLength",
    "KeyValues3_ArrayAddToTail",
    "KeyValues3_GetArrayElement",
    "KeyValues3_ArrayRemoveMultiple",
    "KeyValues3_FindMember",
    "KeyValues3_FindOrCreateMember",
    "KeyValues3_SetToEmptyTable",
    "KeyValues3_GetMemberCount",
    "KeyValues3_GetMember",
    "KeyValues3_GetMemberName",
    "KeyValues3_GetBinaryBlobSize",
    "KeyValues3_CopyBinaryBlob",
    "KeyValues3_Save",
    "KeyValues3_SaveToFile",
    "LZ4Glue_CompressBound",
    "LZ4Glue_Compress",
    "LZ4Glue_CompressHC",
    "LZ4Glue_Decompress",
    "LZ4Glue_CompressFrameBound",
    "LZ4Glue_CompressFrame",
    "LZ4Glue_GetFrameContentSize",
    "LZ4Glue_DecompressFrame",
    "MeshGlue_CreateRenderMesh",
    "MeshGlue_GetModelNumVertices",
    "MeshGlue_GetModelVertices",
    "MeshGlue_GetModelNumIndices",
    "MeshGlue_GetModelIndices",
    "MeshGlue_GetDrawCallVertexCount",
    "MeshGlue_GetDrawCallIndexCount",
    "MeshGlue_GetDrawCallStreams",
    "MeshGlue_ReadDrawCall",
    "MeshGlue_GetModelIndexCount",
    "MeshGlue_GetModelIndexStart",
    "MeshGlue_GetModelBaseVertex",
    "MeshGlue_GetModelLodIndexCount",
    "MeshGlue_SetMeshMaterial",
    "MeshGlue_SetMeshPrimType",
    "MeshGlue_SetMeshBounds",
    "MeshGlue_SetMeshUvDensity",
    "MeshGlue_SetMeshVertexRange",
    "MeshGlue_SetMeshIndexRange",
    "MeshGlue_AddMeshDrawCall",
    "MeshGlue_SetMeshVertexBuffer",
    "MeshGlue_SetMeshIndexBuffer",
    "MeshGlue_TriangulatePolygon",
    "MeshGlue_ClipPolygonLineSegment",
    "MeshGlue_GenerateUVsForTriangles",
    "MeshGlue_SerializeMeshBuffers",
    "MeshGlue_SerializeMeshData",
    "MeshGlue_SerializeModelData",
    "MeshGlue_SerializePhysicsData",
    "MeshGlue_SerializeHeightField",
    "MeshGlue_SerializePhysicsDataFromAggregate",
    "MeshGlue_BuildAggregateData",
    "MeshGlue_SetMeshMorphData",
    "NativeLowLevel_Copy",
    "NativeLowLevel_MurmurHash64",
    "OpusDecoder_Open",
    "OpusDecoder_Decode",
    "OpusDecoder_Close",
    "PhysicsTrace_Trace",
    "PhysicsTrace_TraceAll",
    "PhysicsTrace_TraceAgainstCapsule",
    "PhysicsTrace_TraceAgainstBBox",
    "PhysicsTrace_TraceAgainstSphere",
    "Profiler_RegisterScope",
    "Profiler_GetScopeName",
    "Profiler_GetScopeFile",
    "Profiler_GetScopeLine",
    "Profiler_Label",
    "Profiler_GetLabel",
    "Profiler_AttachThread",
    "Profiler_ScopesActive",
    "Profiler_Begin",
    "Profiler_End",
    "Profiler_Start",
    "Profiler_Stop",
    "Profiler_Now",
    "Profiler_ThreadId",
    "Profiler_Frequency",
    "Profiler_DroppedEvents",
    "Profiler_ThreadSlots",
    "Profiler_Drain",
    "RenderTools_GetWorldWind",
    "RenderTools_GetTextureLodScale",
    "RsrcRdrGl_BlockCount",
    "RsrcRdrGl_BlockType",
    "RsrcRdrGl_BlockOffset",
    "RsrcRdrGl_BlockSize",
    "RsrcRdrGl_LoadKV3",
    "RsrcRdrGl_TextureField",
    "RsrcRdrGl_TextureReflectivity",
    "RsrcRdrGl_DecompressTexture",
    "RsrcRdrGl_SoundField",
    "RsrcRdrGl_SoundArray",
    "RnCapsuleDesc_t_GetOutline",
    "Get__RnCapsuleDesc_t_m_Capsule",
    "Set__RnCapsuleDesc_t_m_Capsule",
    "Get__RnCapsuleDesc_t_m_nCollisionAttributeIndex",
    "Set__RnCapsuleDesc_t_m_nCollisionAttributeIndex",
    "Get__RnCapsuleDesc_t_m_nSurfacePropertyIndex",
    "Set__RnCapsuleDesc_t_m_nSurfacePropertyIndex",
    "RnHullDesc_t_GetHull",
    "Get__RnHullDesc_t_m_nCollisionAttributeIndex",
    "Set__RnHullDesc_t_m_nCollisionAttributeIndex",
    "Get__RnHullDesc_t_m_nSurfacePropertyIndex",
    "Set__RnHullDesc_t_m_nSurfacePropertyIndex",
    "RnHull_t_GetVertexCount",
    "RnHull_t_GetEdgeCount",
    "RnHull_t_GetVolume",
    "RnHull_t_GetMassCenter",
    "RnHull_t_GetCentroid",
    "RnHull_t_GetSurfaceArea",
    "RnHull_t_GetMemory",
    "RnHull_t_GetBbox",
    "RnHull_t_GetVertex",
    "RnHull_t_GetEdgeVertex",
    "RnMeshDesc_t_GetMesh",
    "Get__RnMeshDesc_t_m_nCollisionAttributeIndex",
    "Set__RnMeshDesc_t_m_nCollisionAttributeIndex",
    "Get__RnMeshDesc_t_m_nSurfacePropertyIndex",
    "Set__RnMeshDesc_t_m_nSurfacePropertyIndex",
    "RnMesh_t_GetTriangleCount",
    "RnMesh_t_GetVertexCount",
    "RnMesh_t_GetVertex",
    "RnMesh_t_GetHeight",
    "RnMesh_t_GetMemory",
    "RnMesh_t_GetBbox",
    "RnMesh_t_GetMaterialCount",
    "RnMesh_t_GetTriangleMaterial",
    "RnMesh_t_GetTriangleIndices",
    "RnMesh_t_GetTriangle",
    "RnSphereDesc_t_GetOutline",
    "Get__RnSphereDesc_t_m_Sphere",
    "Set__RnSphereDesc_t_m_Sphere",
    "Get__RnSphereDesc_t_m_nCollisionAttributeIndex",
    "Set__RnSphereDesc_t_m_nCollisionAttributeIndex",
    "Get__RnSphereDesc_t_m_nSurfacePropertyIndex",
    "Set__RnSphereDesc_t_m_nSurfacePropertyIndex",
    "Steam_Apps_IsInstalled",
    "Steam_Apps_IsDlcInstalled",
    "Steam_Apps_IsOwned",
    "Steam_Apps_GetCommandLine",
    "Steam_Apps_GetAppInstallDir",
    "Steam_Auth_RequestWebTicket",
    "Steam_Auth_CancelWebTicket",
    "Steam_Auth_GetTicket",
    "Steam_Auth_BeginSession",
    "Steam_Auth_EndSession",
    "Steam_Auth_CancelTicket",
    "Steam_Friends_IsAvailable",
    "Steam_Friends_GetAnimatedAvatarUrlResult",
    "Steam_Friends_RequestEquippedProfileItems",
    "Steam_Friends_GetPersonaName",
    "Steam_Friends_GetFriendIds",
    "Steam_Friends_GetFriendRelationship",
    "Steam_Friends_GetFriendPersonaState",
    "Steam_Friends_GetFriendPersonaName",
    "Steam_Friends_GetPlayerNickname",
    "Steam_Friends_GetFriendGamePlayed",
    "Steam_Friends_RequestUserInformation",
    "Steam_Friends_GetAvatar",
    "Steam_Friends_ActivateGameOverlayToUser",
    "Steam_Friends_ActivateGameOverlayToWebPage",
    "Steam_Friends_ActivateGameOverlayInviteDialog",
    "Steam_Friends_InviteUserToGame",
    "Steam_Friends_GetFriendRichPresence",
    "Steam_Friends_SetRichPresence",
    "Steam_Friends_ClearRichPresence",
    "Steam_GameServer_IsAvailable",
    "Steam_GameServer_SetServerName",
    "Steam_GameServer_SetMapName",
    "Steam_GameServer_SetGameTags",
    "Steam_GameServer_SetKeyValue",
    "Steam_GameServer_SetAdvertiseServerActive",
    "Steam_GameServer_SetAdvertisement",
    "Steam_GameServer_SetPasswordProtected",
    "Steam_GameServer_LogOn",
    "Steam_GameServer_LogOff",
    "Steam_GameServer_ConfigureDedicatedServer",
    "Steam_GameServer_IsLoggedOn",
    "Steam_GameServer_GetPublicIP",
    "Steam_GameServer_Initialize",
    "Steam_GameServer_GetSteamId",
    "Steam_GameServer_Shutdown",
    "Steam_HtmlSurface_GetBrowserReadyResult",
    "Steam_HtmlSurface_Initialize",
    "Steam_HtmlSurface_Shutdown",
    "Steam_HtmlSurface_CreateBrowser",
    "Steam_HtmlSurface_RemoveBrowser",
    "Steam_HtmlSurface_LoadURL",
    "Steam_HtmlSurface_ExecuteJavascript",
    "Steam_HtmlSurface_SetSize",
    "Steam_HtmlSurface_SetKeyFocus",
    "Steam_HtmlSurface_SetBackgroundMode",
    "Steam_HtmlSurface_SetDPIScalingFactor",
    "Steam_HtmlSurface_SetKeyState",
    "Steam_HtmlSurface_KeyChar",
    "Steam_HtmlSurface_SetMouseButtonState",
    "Steam_HtmlSurface_MouseMove",
    "Steam_HtmlSurface_MouseWheel",
    "Steam_Inventory_GetAllItems",
    "Steam_Inventory_GetDefinitionProperties",
    "Steam_Inventory_StartPurchase",
    "Steam_Inventory_GetPurchaseResult",
    "Steam_Inventory_Deserialize",
    "SteamInventory_Result_Dispose",
    "SteamInventory_Result_IsPending",
    "SteamInventory_Result_IsOk",
    "SteamInventory_Result_GetItemsJson",
    "SteamInventory_Result_Serialize",
    "Steam_Matchmaking_GetLobbyCreatedResult",
    "Steam_Matchmaking_GetLobbyEnterResult",
    "Steam_Matchmaking_GetLobbyListResult",
    "Steam_Matchmaking_IsAvailable",
    "Steam_Matchmaking_RequestLobbyList",
    "Steam_Matchmaking_CreateLobby",
    "Steam_Matchmaking_JoinLobby",
    "Steam_Matchmaking_LeaveLobby",
    "Steam_Matchmaking_InviteUserToLobby",
    "Steam_Matchmaking_GetNumLobbyMembers",
    "Steam_Matchmaking_GetLobbyMemberIds",
    "Steam_Matchmaking_GetLobbyData",
    "Steam_Matchmaking_SetLobbyData",
    "Steam_Matchmaking_GetLobbyMetadata",
    "Steam_Matchmaking_DeleteLobbyData",
    "Steam_Matchmaking_RequestLobbyData",
    "Steam_Matchmaking_GetLobbyMemberData",
    "Steam_Matchmaking_SetLobbyMemberData",
    "Steam_Matchmaking_SendLobbyChatMsg",
    "Steam_Matchmaking_SetLobbyMemberLimit",
    "Steam_Matchmaking_GetLobbyMemberLimit",
    "Steam_Matchmaking_SetLobbyType",
    "Steam_Matchmaking_GetLobbyOwner",
    "Steam_Matchmaking_SetLobbyOwner",
    "StmMtchmkng_ServerList_Create",
    "StmMtchmkng_ServerList_Destroy",
    "StmMtchmkng_ServerList_StartQuery",
    "StmMtchmkng_ServerList_AddFilter",
    "StmMtchmkng_ServerList_Invalidate",
    "StmMtchmkng_ServerList_RequestRules",
    "StmMtchmkng_ServerList_RequestPlayers",
    "StmMtchmkng_ServerList_CancelPlayers",
    "StmNtwrkng_Messages_IsAvailable",
    "StmNtwrkng_Messages_GetSessionStatus",
    "StmNtwrkng_Messages_SendMessageToUser",
    "StmNtwrkng_Messages_ReceiveMessagesOnChannel",
    "StmNtwrkng_Messages_AcceptSessionWithUser",
    "StmNtwrkng_Messages_CloseChannelWithUser",
    "StmNtwrkng_Messages_CloseSessionWithUser",
    "StmNtwrkng_Messages_GetMessageData",
    "StmNtwrkng_Messages_ReleaseMessages",
    "StmNtwrkng_Messages_GetConnectionStats",
    "StmNtwrkng_Messages_GetRelayPOP",
    "StmNtwrkng_Sockets_CreateListenSocketP2P",
    "StmNtwrkng_Sockets_CreateListenSocketIP",
    "StmNtwrkng_Sockets_CreateListenSocketP2PFakeIP",
    "StmNtwrkng_Sockets_BeginAsyncRequestFakeIP",
    "StmNtwrkng_Sockets_CloseListenSocket",
    "StmNtwrkng_Sockets_GetListenSocketAddress",
    "StmNtwrkng_Sockets_GetRemoteAddress",
    "StmNtwrkng_Sockets_GetIdentity",
    "StmNtwrkng_Sockets_CreatePollGroup",
    "StmNtwrkng_Sockets_DestroyPollGroup",
    "StmNtwrkng_Sockets_SetConnectionPollGroup",
    "StmNtwrkng_Sockets_ReceiveMessagesOnPollGroup",
    "StmNtwrkng_Sockets_ConnectP2P",
    "StmNtwrkng_Sockets_ConnectByIPAddress",
    "StmNtwrkng_Sockets_CloseConnection",
    "StmNtwrkng_Sockets_DropConnection",
    "StmNtwrkng_Sockets_SendMessages",
    "StmNtwrkng_Sockets_ReceiveMessagesOnConnection",
    "StmNtwrkng_Sockets_IsAvailable",
    "StmNtwrkng_Sockets_GetConnectionStats",
    "StmNtwrkng_Sockets_UpdateSendRate",
    "StmNtwrkng_Sockets_GetRelayPOP",
    "StmNtwrkng_Sockets_Initialize",
    "StmNtwrkng_Utils_SetDebugOutputEnabled",
    "StmNtwrkng_Utils_GetRelayNetworkStatus",
    "StmNtwrkng_Utils_AllocateMessage",
    "StmNtwrkng_Utils_SetSendRate",
    "StmNtwrkng_Utils_SetSimulatedNetworkConditions",
    "StmNtwrkng_Utils_GetLocalPingLocationString",
    "StmNtwrkng_Utils_EstimatePingFromLocationString",
    "Steam_RemoteStorage_DownloadPreview",
    "Steam_RemoteStorage_ReadDownloadedPreviewResult",
    "Steam_Runtime_RunCallbacks",
    "Steam_Screenshots_WriteScreenshot",
    "Steam_User_IsAvailable",
    "Steam_User_IsLoggedOn",
    "Steam_User_GetSteamId",
    "Steam_Utils_IsOverlayEnabled",
    "Steam_Utils_IsSteamRunningOnSteamDeck",
    "Steam_Utils_GetImageSize",
    "Steam_Utils_GetImageRGBA",
    "Steam_Utils_GetCallStatus",
    "Steam_Utils_InitFilterText",
    "Steam_Utils_FilterText",
    "Steam_Workshop_StartQuery",
    "Steam_Workshop_CancelQuery",
    "Steam_Workshop_ShutdownClientQueries",
    "Steam_Workshop_GetVote",
    "Steam_Workshop_GetVoteResult",
    "Steam_Workshop_SetVote",
    "Steam_Workshop_GetVoteUpdateResult",
    "Steam_Workshop_SetFavourite",
    "Steam_Workshop_GetFavouriteUpdateResult",
    "Steam_Workshop_GetSubscribedJson",
    "Steam_Workshop_GetDownloadedJson",
    "Steam_Workshop_MarkDownloadedItemAsUnused",
    "Steam_Workshop_GetItemJson",
    "Steam_Workshop_DownloadItem",
    "Steam_Workshop_SubscribeItem",
    "Steam_Workshop_UnsubscribeItem",
    "Steam_Workshop_StartPlaytimeTracking",
    "Steam_Workshop_StopPlaytimeTracking",
    "Steam_Workshop_InitWorkshopForGameServer",
    "SteamWorkshop_Update_CreateCommunityItem",
    "SteamWorkshop_Update_CreateMtxItem",
    "SteamWorkshop_Update_GetCreatedItem",
    "SteamWorkshop_Update_OpenCommunityItem",
    "SteamWorkshop_Update_Dispose",
    "SteamWorkshop_Update_GetPublishedFileId",
    "SteamWorkshop_Update_Submit",
    "SteamWorkshop_Update_GetSubmitResult",
    "SteamWorkshop_Update_ChangeDependency",
    "SteamWorkshop_Update_GetDependencyResult",
    "SteamWorkshop_Update_GetProgress",
    "SteamWorkshop_Update_NeedsLegalAgreement",
    "ThreadJob_Begin",
    "ThreadJob_End",
    "ThreadJob_Name",
    "VPhysXBodyPart_t_GetSphereCount",
    "VPhysXBodyPart_t_GetSphere",
    "VPhysXBodyPart_t_GetCapsuleCount",
    "VPhysXBodyPart_t_GetCapsule",
    "VPhysXBodyPart_t_GetHullCount",
    "VPhysXBodyPart_t_GetHull",
    "VPhysXBodyPart_t_GetMeshCount",
    "VPhysXBodyPart_t_GetMesh",
    "VPhysXBodyPart_t_GetCollisionAttributeCount",
    "VPhysXBodyPart_t_GetCollisionAttributeIndex",
    "Get__VPhysXBodyPart_t_m_nFlags",
    "Set__VPhysXBodyPart_t_m_nFlags",
    "Get__VPhysXBodyPart_t_m_flMass",
    "Set__VPhysXBodyPart_t_m_flMass",
    "Get__VPhysXBodyPart_t_m_nCollisionAttributeIndex",
    "Set__VPhysXBodyPart_t_m_nCollisionAttributeIndex",
    "Get__VPhysXBodyPart_t_m_flInertiaScale",
    "Set__VPhysXBodyPart_t_m_flInertiaScale",
    "Get__VPhysXBodyPart_t_m_flLinearDamping",
    "Set__VPhysXBodyPart_t_m_flLinearDamping",
    "Get__VPhysXBodyPart_t_m_flAngularDamping",
    "Set__VPhysXBodyPart_t_m_flAngularDamping",
    "Get__VPhysXBodyPart_t_m_flGravityScale",
    "Set__VPhysXBodyPart_t_m_flGravityScale",
    "Get__VPhysXBodyPart_t_m_bOverrideMassCenter",
    "Set__VPhysXBodyPart_t_m_bOverrideMassCenter",
    "Get__VPhysXBodyPart_t_m_vMassCenterOverride",
    "Set__VPhysXBodyPart_t_m_vMassCenterOverride",
    "VPhysXJoint_t_GetLinearLimitMin",
    "VPhysXJoint_t_GetLinearLimitMax",
    "VPhysXJoint_t_GetSwingLimitMin",
    "VPhysXJoint_t_GetSwingLimitMax",
    "VPhysXJoint_t_GetTwistLimitMin",
    "VPhysXJoint_t_GetTwistLimitMax",
    "VPhysXJoint_t_SetLinearLimitMin",
    "VPhysXJoint_t_SetLinearLimitMax",
    "VPhysXJoint_t_SetSwingLimitMin",
    "VPhysXJoint_t_SetSwingLimitMax",
    "VPhysXJoint_t_SetTwistLimitMin",
    "VPhysXJoint_t_SetTwistLimitMax",
    "Get__VPhysXJoint_t_m_nType",
    "Set__VPhysXJoint_t_m_nType",
    "Get__VPhysXJoint_t_m_nBody1",
    "Set__VPhysXJoint_t_m_nBody1",
    "Get__VPhysXJoint_t_m_nBody2",
    "Set__VPhysXJoint_t_m_nBody2",
    "Get__VPhysXJoint_t_m_nFlags",
    "Set__VPhysXJoint_t_m_nFlags",
    "Get__VPhysXJoint_t_m_bEnableCollision",
    "Set__VPhysXJoint_t_m_bEnableCollision",
    "Get__VPhysXJoint_t_m_bEnableLinearLimit",
    "Set__VPhysXJoint_t_m_bEnableLinearLimit",
    "Get__VPhysXJoint_t_m_bEnableLinearMotor",
    "Set__VPhysXJoint_t_m_bEnableLinearMotor",
    "Get__VPhysXJoint_t_m_vLinearTargetVelocity",
    "Set__VPhysXJoint_t_m_vLinearTargetVelocity",
    "Get__VPhysXJoint_t_m_flMaxForce",
    "Set__VPhysXJoint_t_m_flMaxForce",
    "Get__VPhysXJoint_t_m_bEnableSwingLimit",
    "Set__VPhysXJoint_t_m_bEnableSwingLimit",
    "Get__VPhysXJoint_t_m_bEnableTwistLimit",
    "Set__VPhysXJoint_t_m_bEnableTwistLimit",
    "Get__VPhysXJoint_t_m_bEnableAngularMotor",
    "Set__VPhysXJoint_t_m_bEnableAngularMotor",
    "Get__VPhysXJoint_t_m_vAngularTargetVelocity",
    "Set__VPhysXJoint_t_m_vAngularTargetVelocity",
    "Get__VPhysXJoint_t_m_flMaxTorque",
    "Set__VPhysXJoint_t_m_flMaxTorque",
    "Get__VPhysXJoint_t_m_flLinearFrequency",
    "Set__VPhysXJoint_t_m_flLinearFrequency",
    "Get__VPhysXJoint_t_m_flLinearDampingRatio",
    "Set__VPhysXJoint_t_m_flLinearDampingRatio",
    "Get__VPhysXJoint_t_m_flAngularFrequency",
    "Set__VPhysXJoint_t_m_flAngularFrequency",
    "Get__VPhysXJoint_t_m_flAngularDampingRatio",
    "Set__VPhysXJoint_t_m_flAngularDampingRatio",
    "Get__VPhysXJoint_t_m_flLinearStrength",
    "Set__VPhysXJoint_t_m_flLinearStrength",
    "Get__VPhysXJoint_t_m_flAngularStrength",
    "Set__VPhysXJoint_t_m_flAngularStrength",
    "Get__VPhysXJoint_t_m_bLinearMotorIsSpring",
    "Set__VPhysXJoint_t_m_bLinearMotorIsSpring",
    "Get__VPhysXJoint_t_m_bAngularMotorIsSpring",
    "Set__VPhysXJoint_t_m_bAngularMotorIsSpring",
    "Get__VPhysXJoint_t_m_flLinearTargetPosition",
    "Set__VPhysXJoint_t_m_flLinearTargetPosition",
    "Get__VPhysXJoint_t_m_flAngularTargetAngle",
    "Set__VPhysXJoint_t_m_flAngularTargetAngle",
    "Get__VPhysXJoint_t_m_qAngularTargetRotation",
    "Set__VPhysXJoint_t_m_qAngularTargetRotation",
    "Get__VPhysXJoint_t_m_bOverrideFriction",
    "Set__VPhysXJoint_t_m_bOverrideFriction",
    "Get__VPhysXJoint_t_m_flFriction",
    "Set__VPhysXJoint_t_m_flFriction",
    "Get__VPhysXJoint_t_m_Frame1",
    "Set__VPhysXJoint_t_m_Frame1",
    "Get__VPhysXJoint_t_m_Frame2",
    "Set__VPhysXJoint_t_m_Frame2",
    "VoiceGlue_GetRecordingDeviceCount",
    "VoiceGlue_GetRecordingDeviceName",
    "VoiceGlue_GetDefaultRecordingDeviceName",
    "VoiceGlue_OpenCapture",
    "VoiceGlue_CloseCapture",
    "VoiceGlue_ReadCapture",
    "VoiceGlue_CreateEncoder",
    "VoiceGlue_DestroyEncoder",
    "VoiceGlue_Encode",
    "VoiceGlue_CreateDecoder",
    "VoiceGlue_DestroyDecoder",
    "VoiceGlue_Decode",
    "WindowsGlue_FindFile",
    "g_pnmtnSystmtls_MaintainDecodeCaches",
    "g_pngnSrvcMgr_ExitMainLoop",
    "g_pFllFlSystm_GetSymLink",
    "g_pFllFlSystm_AddSymLink",
    "g_pFllFlSystm_RemoveSymLink",
    "g_pFllFlSystm_FileExists",
    "g_pFllFlSystm_ResetProjectPaths",
    "g_pFllFlSystm_AddProjectPath",
    "g_pFllFlSystm_AddCloudPath",
    "g_pInputSystem_RegisterWindowWithSDL",
    "g_pInputSystem_UnregisterWindowFromSDL",
    "g_pInputSystem_SetEditorMainWindow",
    "g_pInputSystem_SetGameFocus",
    "g_pMtrlSystm2_CreateRawMaterial",
    "g_pMtrlSystm2_CreateProceduralMaterialCopy",
    "g_pMtrlSystm2_SetShaderAlias",
    "g_pPhysicsSystem_NumWorlds",
    "g_pPhysicsSystem_CreateWorldWithThreading",
    "g_pPhysicsSystem_DestroyWorld",
    "g_pPhysicsSystem_GetSurfacePropertyController",
    "g_pPhysicsSystem_CastHeightField",
    "g_pPhysicsSystem_GetAggregateData",
    "g_pPhysicsSystem_UpdateSurfaceProperties",
    "g_pRsrcCmplrSyst_GenerateResourceFile",
    "g_pRsrcCmplrSyst_GenerateResourceFile_1",
    "g_pRsrcCmplrSyst_GenerateResourceBytes",
    "g_pRsrcCmplrSyst_CompileFile",
    "g_pRsrcCmplrSyst_RunBuildJob",
    "g_pRsrcCmplrSyst_MountBuildJobStaging",
    "g_pRsrcCmplrSyst_UnloadBuildJobs",
    "g_pRsrcCmplrSyst_HasLoadedCompiledFile",
    "g_pRsrcCmplrSyst_RunMainThreadWork",
    "g_pRsrcCmplrSyst_ModelGameData",
    "g_pRsrcCmplrSyst_FindAssetTypeExtension",
    "g_pRsrcCmplrSyst_IsImageExtension",
    "g_pRsrcCmplrSyst_SpecialDependencyFingerprint",
    "g_pRsrcCmplrSyst_GenerateResourceFileForced",
    "g_pRsrcSystm_ReloadSymlinkedResidentResources",
    "g_pRsrcSystm_UpdateSimple",
    "g_pRsrcSystm_HandlesResource",
    "g_pRsrcSystm_HasPendingWork",
    "g_pRsrcSystm_GetNumPendingStreamingRequests",
    "g_pRsrcSystm_IsShuttingDown",
    "g_pRsrcSystm_InvalidateDatabase",
    "g_pRsrcSystm_NotifyMetaFileChanged",
    "g_pRsrcSystm_LoadResourceInManifest",
    "g_pRsrcSystm_ReloadResource",
    "g_pRsrcSystm_DestroyResourceManifest",
    "g_pRsrcSystm_IsManifestLoaded",
    "g_pRsrcSystm_GetAllCodeManifests",
    "g_pRsrcSystm_ResolvePathToGuid",
    "g_pRsrcSystm_GetOrCreateGuid",
    "g_pRsrcSystm_ResolvePackagePath",
    "g_pRsrcSystm_ResolveGuidToPath",
    "g_pRsrcSystm_NeedsGuidWrite",
    "global_Plat_ScreenToWindowCoords",
    "global_Plat_WindowToScreenCoords",
    "global_Plat_MessageBox",
    "global_Plat_SafeRemoveFile",
    "global_Plat_SetModuleFilename",
    "global_Plat_SetCurrentDirectory",
    "global_Plat_GetCurrentFrame",
    "global_Plat_SetCurrentFrame",
    "global_Plat_ChangeCurrentFrame",
    "global_Plat_IsRunningOnCustomerMachine",
    "global_IsRetail",
    "global_HasLaunchParameter",
    "global_Plat_SetNoAssert",
    "global_Plat_ExitProcess",
    "global_GetGameRootFolder",
    "global_GetGameSearchPath",
    "global_SourceEngineUnitTestInit",
    "global_SourceEngineInitStartupWindow",
    "global_SourceEnginePreInit",
    "global_SourceEngineInit",
    "global_SourceEnginePanelAppInit",
    "global_SourceEnginePanelAppFrame",
    "global_SourceEngineFrame",
    "global_SourceEngineShutdown",
    "global_AppIsDedicatedServer",
    "global_ToolsStallMonitor_IndicateActivity",
    "globalBox2d_b2CreateWorld",
    "globalBox2d_b2CreateBody",
    "globalBox2d_b2CreateCircleShape",
    "globalBox2d_b2CreateSegmentShape",
    "globalBox2d_b2CreateCapsuleShape",
    "globalBox2d_b2CreatePolygonShape",
    "globalBox2d_b2CreateChain",
    "globalBox2d_b2CreateDistanceJoint",
    "globalBox2d_b2CreateMotorJoint",
    "globalBox2d_b2CreateFilterJoint",
    "globalBox2d_b2CreatePrismaticJoint",
    "globalBox2d_b2CreateRevoluteJoint",
    "globalBox2d_b2CreateWeldJoint",
    "globalBox2d_b2CreateWheelJoint",
    "globalBox2d_b2World_Explode",
    "globalBox2d_b2DestroyWorld",
    "globalBox2d_b2SetLengthUnitsPerMeter",
    "globalBox2d_b2GetLengthUnitsPerMeter",
    "globalBox2d_b2World_IsValid",
    "globalBox2d_b2World_Step",
    "globalBox2d_b2World_Draw",
    "globalBox2d_b2World_GetBodyEvents",
    "globalBox2d_b2World_GetSensorEvents",
    "globalBox2d_b2World_GetContactEvents",
    "globalBox2d_b2World_GetJointEvents",
    "globalBox2d_b2World_OverlapAABB",
    "globalBox2d_b2World_OverlapShape",
    "globalBox2d_b2World_CastRay",
    "globalBox2d_b2World_CastRayClosest",
    "globalBox2d_b2World_CastShape",
    "globalBox2d_b2World_CastMover",
    "globalBox2d_b2World_CollideMover",
    "globalBox2d_b2World_EnableSleeping",
    "globalBox2d_b2World_IsSleepingEnabled",
    "globalBox2d_b2World_EnableContinuous",
    "globalBox2d_b2World_IsContinuousEnabled",
    "globalBox2d_b2World_SetRestitutionThreshold",
    "globalBox2d_b2World_GetRestitutionThreshold",
    "globalBox2d_b2World_SetHitEventThreshold",
    "globalBox2d_b2World_GetHitEventThreshold",
    "globalBox2d_b2World_SetCustomFilterCallback",
    "globalBox2d_b2World_SetPreSolveCallback",
    "globalBox2d_b2World_SetGravity",
    "globalBox2d_b2World_GetGravity",
    "globalBox2d_b2World_SetContactTuning",
    "globalBox2d_b2World_SetContactRecycleDistance",
    "globalBox2d_b2World_GetContactRecycleDistance",
    "globalBox2d_b2World_SetMaximumLinearSpeed",
    "globalBox2d_b2World_GetMaximumLinearSpeed",
    "globalBox2d_b2World_EnableWarmStarting",
    "globalBox2d_b2World_IsWarmStartingEnabled",
    "globalBox2d_b2World_GetAwakeBodyCount",
    "globalBox2d_b2World_GetProfile",
    "globalBox2d_b2World_GetCounters",
    "globalBox2d_b2World_SetUserData",
    "globalBox2d_b2World_GetUserData",
    "globalBox2d_b2World_SetFrictionCallback",
    "globalBox2d_b2World_SetRestitutionCallback",
    "globalBox2d_b2World_DumpMemoryStats",
    "globalBox2d_b2World_RebuildStaticTree",
    "globalBox2d_b2World_EnableSpeculative",
    "globalBox2d_b2World_GetMaxCapacity",
    "globalBox2d_b2World_GetWorkerCount",
    "globalBox2d_b2World_SetWorkerCount",
    "globalBox2d_b2DestroyBody",
    "globalBox2d_b2Body_IsValid",
    "globalBox2d_b2Body_GetType",
    "globalBox2d_b2Body_SetType",
    "globalBox2d_b2Body_SetName",
    "globalBox2d_b2Body_GetName",
    "globalBox2d_b2Body_SetUserData",
    "globalBox2d_b2Body_GetUserData",
    "globalBox2d_b2Body_GetPosition",
    "globalBox2d_b2Body_GetRotation",
    "globalBox2d_b2Body_GetTransform",
    "globalBox2d_b2Body_SetTransform",
    "globalBox2d_b2Body_GetLocalPoint",
    "globalBox2d_b2Body_GetWorldPoint",
    "globalBox2d_b2Body_GetLocalVector",
    "globalBox2d_b2Body_GetWorldVector",
    "globalBox2d_b2Body_GetLinearVelocity",
    "globalBox2d_b2Body_GetAngularVelocity",
    "globalBox2d_b2Body_SetLinearVelocity",
    "globalBox2d_b2Body_SetAngularVelocity",
    "globalBox2d_b2Body_SetTargetTransform",
    "globalBox2d_b2Body_GetLocalPointVelocity",
    "globalBox2d_b2Body_GetWorldPointVelocity",
    "globalBox2d_b2Body_ApplyForce",
    "globalBox2d_b2Body_ApplyForceToCenter",
    "globalBox2d_b2Body_ApplyTorque",
    "globalBox2d_b2Body_ClearForces",
    "globalBox2d_b2Body_ApplyLinearImpulse",
    "globalBox2d_b2Body_ApplyLinearImpulseToCenter",
    "globalBox2d_b2Body_ApplyAngularImpulse",
    "globalBox2d_b2Body_GetMass",
    "globalBox2d_b2Body_GetRotationalInertia",
    "globalBox2d_b2Body_GetLocalCenterOfMass",
    "globalBox2d_b2Body_GetWorldCenterOfMass",
    "globalBox2d_b2Body_SetMassData",
    "globalBox2d_b2Body_GetMassData",
    "globalBox2d_b2Body_ApplyMassFromShapes",
    "globalBox2d_b2Body_SetLinearDamping",
    "globalBox2d_b2Body_GetLinearDamping",
    "globalBox2d_b2Body_SetAngularDamping",
    "globalBox2d_b2Body_GetAngularDamping",
    "globalBox2d_b2Body_SetGravityScale",
    "globalBox2d_b2Body_GetGravityScale",
    "globalBox2d_b2Body_IsAwake",
    "globalBox2d_b2Body_SetAwake",
    "globalBox2d_b2Body_WakeTouching",
    "globalBox2d_b2Body_EnableSleep",
    "globalBox2d_b2Body_IsSleepEnabled",
    "globalBox2d_b2Body_SetSleepThreshold",
    "globalBox2d_b2Body_GetSleepThreshold",
    "globalBox2d_b2Body_IsEnabled",
    "globalBox2d_b2Body_Disable",
    "globalBox2d_b2Body_Enable",
    "globalBox2d_b2Body_SetMotionLocks",
    "globalBox2d_b2Body_GetMotionLocks",
    "globalBox2d_b2Body_SetBullet",
    "globalBox2d_b2Body_IsBullet",
    "globalBox2d_b2Body_EnableContactEvents",
    "globalBox2d_b2Body_EnableHitEvents",
    "globalBox2d_b2Body_GetWorld",
    "globalBox2d_b2Body_GetShapeCount",
    "globalBox2d_b2Body_GetShapes",
    "globalBox2d_b2Body_GetJointCount",
    "globalBox2d_b2Body_GetJoints",
    "globalBox2d_b2Body_GetContactCapacity",
    "globalBox2d_b2Body_GetContactData",
    "globalBox2d_b2Body_ComputeAABB",
    "globalBox2d_b2DestroyShape",
    "globalBox2d_b2Shape_IsValid",
    "globalBox2d_b2Shape_GetType",
    "globalBox2d_b2Shape_GetBody",
    "globalBox2d_b2Shape_GetWorld",
    "globalBox2d_b2Shape_IsSensor",
    "globalBox2d_b2Shape_SetUserData",
    "globalBox2d_b2Shape_GetUserData",
    "globalBox2d_b2Shape_SetDensity",
    "globalBox2d_b2Shape_GetDensity",
    "globalBox2d_b2Shape_SetFriction",
    "globalBox2d_b2Shape_GetFriction",
    "globalBox2d_b2Shape_SetRestitution",
    "globalBox2d_b2Shape_GetRestitution",
    "globalBox2d_b2Shape_SetUserMaterial",
    "globalBox2d_b2Shape_GetUserMaterial",
    "globalBox2d_b2Shape_SetSurfaceMaterial",
    "globalBox2d_b2Shape_GetSurfaceMaterial",
    "globalBox2d_b2Shape_GetFilter",
    "globalBox2d_b2Shape_SetFilter",
    "globalBox2d_b2Shape_EnableSensorEvents",
    "globalBox2d_b2Shape_AreSensorEventsEnabled",
    "globalBox2d_b2Shape_EnableContactEvents",
    "globalBox2d_b2Shape_AreContactEventsEnabled",
    "globalBox2d_b2Shape_EnablePreSolveEvents",
    "globalBox2d_b2Shape_ArePreSolveEventsEnabled",
    "globalBox2d_b2Shape_EnableHitEvents",
    "globalBox2d_b2Shape_AreHitEventsEnabled",
    "globalBox2d_b2Shape_TestPoint",
    "globalBox2d_b2Shape_RayCast",
    "globalBox2d_b2Shape_GetCircle",
    "globalBox2d_b2Shape_GetSegment",
    "globalBox2d_b2Shape_GetChainSegment",
    "globalBox2d_b2Shape_GetCapsule",
    "globalBox2d_b2Shape_GetPolygon",
    "globalBox2d_b2Shape_SetCircle",
    "globalBox2d_b2Shape_SetCapsule",
    "globalBox2d_b2Shape_SetSegment",
    "globalBox2d_b2Shape_SetPolygon",
    "globalBox2d_b2Shape_GetParentChain",
    "globalBox2d_b2Shape_GetContactCapacity",
    "globalBox2d_b2Shape_GetContactData",
    "globalBox2d_b2Shape_GetSensorCapacity",
    "globalBox2d_b2Shape_GetSensorData",
    "globalBox2d_b2Shape_GetAABB",
    "globalBox2d_b2Shape_ComputeMassData",
    "globalBox2d_b2Shape_GetClosestPoint",
    "globalBox2d_b2Shape_ApplyWind",
    "globalBox2d_b2DestroyChain",
    "globalBox2d_b2Chain_GetWorld",
    "globalBox2d_b2Chain_GetSegmentCount",
    "globalBox2d_b2Chain_GetSegments",
    "globalBox2d_b2Chain_GetSurfaceMaterialCount",
    "globalBox2d_b2Chain_SetSurfaceMaterial",
    "globalBox2d_b2Chain_GetSurfaceMaterial",
    "globalBox2d_b2Chain_IsValid",
    "globalBox2d_b2DestroyJoint",
    "globalBox2d_b2Joint_IsValid",
    "globalBox2d_b2Joint_GetType",
    "globalBox2d_b2Joint_GetBodyA",
    "globalBox2d_b2Joint_GetBodyB",
    "globalBox2d_b2Joint_GetWorld",
    "globalBox2d_b2Joint_SetLocalFrameA",
    "globalBox2d_b2Joint_GetLocalFrameA",
    "globalBox2d_b2Joint_SetLocalFrameB",
    "globalBox2d_b2Joint_GetLocalFrameB",
    "globalBox2d_b2Joint_SetCollideConnected",
    "globalBox2d_b2Joint_GetCollideConnected",
    "globalBox2d_b2Joint_SetUserData",
    "globalBox2d_b2Joint_GetUserData",
    "globalBox2d_b2Joint_WakeBodies",
    "globalBox2d_b2Joint_GetConstraintForce",
    "globalBox2d_b2Joint_GetConstraintTorque",
    "globalBox2d_b2Joint_GetLinearSeparation",
    "globalBox2d_b2Joint_GetAngularSeparation",
    "globalBox2d_b2Joint_SetConstraintTuning",
    "globalBox2d_b2Joint_GetConstraintTuning",
    "globalBox2d_b2Joint_SetForceThreshold",
    "globalBox2d_b2Joint_GetForceThreshold",
    "globalBox2d_b2Joint_SetTorqueThreshold",
    "globalBox2d_b2Joint_GetTorqueThreshold",
    "globalBox2d_b2DistanceJoint_SetLength",
    "globalBox2d_b2DistanceJoint_GetLength",
    "globalBox2d_b2DistanceJoint_EnableSpring",
    "globalBox2d_b2DistanceJoint_IsSpringEnabled",
    "globalBox2d_b2DistanceJoint_SetSpringForceRange",
    "globalBox2d_b2DistanceJoint_GetSpringForceRange",
    "globalBox2d_b2DistanceJoint_SetSpringHertz",
    "globalBox2d_b2DistanceJoint_SetSpringDampingRatio",
    "globalBox2d_b2DistanceJoint_GetSpringHertz",
    "globalBox2d_b2DistanceJoint_GetSpringDampingRatio",
    "globalBox2d_b2DistanceJoint_EnableLimit",
    "globalBox2d_b2DistanceJoint_IsLimitEnabled",
    "globalBox2d_b2DistanceJoint_SetLengthRange",
    "globalBox2d_b2DistanceJoint_GetMinLength",
    "globalBox2d_b2DistanceJoint_GetMaxLength",
    "globalBox2d_b2DistanceJoint_GetCurrentLength",
    "globalBox2d_b2DistanceJoint_EnableMotor",
    "globalBox2d_b2DistanceJoint_IsMotorEnabled",
    "globalBox2d_b2DistanceJoint_SetMotorSpeed",
    "globalBox2d_b2DistanceJoint_GetMotorSpeed",
    "globalBox2d_b2DistanceJoint_SetMaxMotorForce",
    "globalBox2d_b2DistanceJoint_GetMaxMotorForce",
    "globalBox2d_b2DistanceJoint_GetMotorForce",
    "globalBox2d_b2MotorJoint_SetLinearVelocity",
    "globalBox2d_b2MotorJoint_GetLinearVelocity",
    "globalBox2d_b2MotorJoint_SetAngularVelocity",
    "globalBox2d_b2MotorJoint_GetAngularVelocity",
    "globalBox2d_b2MotorJoint_SetMaxVelocityForce",
    "globalBox2d_b2MotorJoint_GetMaxVelocityForce",
    "globalBox2d_b2MotorJoint_SetMaxVelocityTorque",
    "globalBox2d_b2MotorJoint_GetMaxVelocityTorque",
    "globalBox2d_b2MotorJoint_SetLinearHertz",
    "globalBox2d_b2MotorJoint_GetLinearHertz",
    "globalBox2d_b2MotorJoint_SetLinearDampingRatio",
    "globalBox2d_b2MotorJoint_GetLinearDampingRatio",
    "globalBox2d_b2MotorJoint_SetAngularHertz",
    "globalBox2d_b2MotorJoint_GetAngularHertz",
    "globalBox2d_b2MotorJoint_SetAngularDampingRatio",
    "globalBox2d_b2MotorJoint_GetAngularDampingRatio",
    "globalBox2d_b2MotorJoint_SetMaxSpringForce",
    "globalBox2d_b2MotorJoint_GetMaxSpringForce",
    "globalBox2d_b2MotorJoint_SetMaxSpringTorque",
    "globalBox2d_b2MotorJoint_GetMaxSpringTorque",
    "globalBox2d_b2PrismaticJoint_EnableSpring",
    "globalBox2d_b2PrismaticJoint_IsSpringEnabled",
    "globalBox2d_b2PrismaticJoint_SetSpringHertz",
    "globalBox2d_b2PrismaticJoint_GetSpringHertz",
    "globalBox2d_b2PrismaticJoint_SetSpringDampingRatio",
    "globalBox2d_b2PrismaticJoint_GetSpringDampingRatio",
    "globalBox2d_b2PrismaticJoint_SetTargetTranslation",
    "globalBox2d_b2PrismaticJoint_GetTargetTranslation",
    "globalBox2d_b2PrismaticJoint_EnableLimit",
    "globalBox2d_b2PrismaticJoint_IsLimitEnabled",
    "globalBox2d_b2PrismaticJoint_GetLowerLimit",
    "globalBox2d_b2PrismaticJoint_GetUpperLimit",
    "globalBox2d_b2PrismaticJoint_SetLimits",
    "globalBox2d_b2PrismaticJoint_EnableMotor",
    "globalBox2d_b2PrismaticJoint_IsMotorEnabled",
    "globalBox2d_b2PrismaticJoint_SetMotorSpeed",
    "globalBox2d_b2PrismaticJoint_GetMotorSpeed",
    "globalBox2d_b2PrismaticJoint_SetMaxMotorForce",
    "globalBox2d_b2PrismaticJoint_GetMaxMotorForce",
    "globalBox2d_b2PrismaticJoint_GetMotorForce",
    "globalBox2d_b2PrismaticJoint_GetTranslation",
    "globalBox2d_b2PrismaticJoint_GetSpeed",
    "globalBox2d_b2RevoluteJoint_EnableSpring",
    "globalBox2d_b2RevoluteJoint_IsSpringEnabled",
    "globalBox2d_b2RevoluteJoint_SetSpringHertz",
    "globalBox2d_b2RevoluteJoint_GetSpringHertz",
    "globalBox2d_b2RevoluteJoint_SetSpringDampingRatio",
    "globalBox2d_b2RevoluteJoint_GetSpringDampingRatio",
    "globalBox2d_b2RevoluteJoint_SetTargetAngle",
    "globalBox2d_b2RevoluteJoint_GetTargetAngle",
    "globalBox2d_b2RevoluteJoint_GetAngle",
    "globalBox2d_b2RevoluteJoint_EnableLimit",
    "globalBox2d_b2RevoluteJoint_IsLimitEnabled",
    "globalBox2d_b2RevoluteJoint_GetLowerLimit",
    "globalBox2d_b2RevoluteJoint_GetUpperLimit",
    "globalBox2d_b2RevoluteJoint_SetLimits",
    "globalBox2d_b2RevoluteJoint_EnableMotor",
    "globalBox2d_b2RevoluteJoint_IsMotorEnabled",
    "globalBox2d_b2RevoluteJoint_SetMotorSpeed",
    "globalBox2d_b2RevoluteJoint_GetMotorSpeed",
    "globalBox2d_b2RevoluteJoint_GetMotorTorque",
    "globalBox2d_b2RevoluteJoint_SetMaxMotorTorque",
    "globalBox2d_b2RevoluteJoint_GetMaxMotorTorque",
    "globalBox2d_b2WeldJoint_SetLinearHertz",
    "globalBox2d_b2WeldJoint_GetLinearHertz",
    "globalBox2d_b2WeldJoint_SetLinearDampingRatio",
    "globalBox2d_b2WeldJoint_GetLinearDampingRatio",
    "globalBox2d_b2WeldJoint_SetAngularHertz",
    "globalBox2d_b2WeldJoint_GetAngularHertz",
    "globalBox2d_b2WeldJoint_SetAngularDampingRatio",
    "globalBox2d_b2WeldJoint_GetAngularDampingRatio",
    "globalBox2d_b2WheelJoint_EnableSpring",
    "globalBox2d_b2WheelJoint_IsSpringEnabled",
    "globalBox2d_b2WheelJoint_SetSpringHertz",
    "globalBox2d_b2WheelJoint_GetSpringHertz",
    "globalBox2d_b2WheelJoint_SetSpringDampingRatio",
    "globalBox2d_b2WheelJoint_GetSpringDampingRatio",
    "globalBox2d_b2WheelJoint_EnableLimit",
    "globalBox2d_b2WheelJoint_IsLimitEnabled",
    "globalBox2d_b2WheelJoint_GetLowerLimit",
    "globalBox2d_b2WheelJoint_GetUpperLimit",
    "globalBox2d_b2WheelJoint_SetLimits",
    "globalBox2d_b2WheelJoint_EnableMotor",
    "globalBox2d_b2WheelJoint_IsMotorEnabled",
    "globalBox2d_b2WheelJoint_SetMotorSpeed",
    "globalBox2d_b2WheelJoint_GetMotorSpeed",
    "globalBox2d_b2WheelJoint_SetMaxMotorTorque",
    "globalBox2d_b2WheelJoint_GetMaxMotorTorque",
    "globalBox2d_b2WheelJoint_GetMotorTorque",
    "globalBox2d_b2Contact_IsValid",
    "globalBox2d_b2Contact_GetData",
    "globalBox2d_b2DefaultWorldDef",
    "globalBox2d_b2DefaultBodyDef",
    "globalBox2d_b2DefaultShapeDef",
    "globalBox2d_b2DefaultChainDef",
    "globalBox2d_b2DefaultDistanceJointDef",
    "globalBox2d_b2DefaultMotorJointDef",
    "globalBox2d_b2DefaultFilterJointDef",
    "globalBox2d_b2DefaultPrismaticJointDef",
    "globalBox2d_b2DefaultRevoluteJointDef",
    "globalBox2d_b2DefaultWeldJointDef",
    "globalBox2d_b2DefaultWheelJointDef",
    "globalBox2d_b2DefaultExplosionDef",
    "globalBox2d_b2DefaultFilter",
    "globalBox2d_b2DefaultQueryFilter",
    "globalBox2d_b2DefaultSurfaceMaterial",
    "globalBox2d_b2MakeBox",
    "globalBox2d_b2MakeOffsetBox",
    "globalBox2d_b2ComputeHull",
    "globalBox2d_b2MakePolygon",
    "globalBox2d_b2MakeOffsetPolygon",
    "glblntrpMmry_Free",
    "glblntrpMmry_Alloc",
    "glblntrpMmry_ReleaseFreedMemory",
    "globalOVRLipSync_ovrLipSync_Initialize",
    "globalOVRLipSync_ovrLipSync_Shutdown",
    "globalOVRLipSync_ovrLipSync_DestroyContext",
    "globalOVRLipSync_ovrLipSync_ResetContext",
    "globalOVRLipSync_ovrLipSync_CreateContext",
    "globalOVRLipSync_ovrLipSync_CreateContextEx",
    "globalOVRLipSync_ovrLipSync_SendSignal",
    "globalOVRLipSync_ovrLipSync_ProcessFrameEx",
    "globalSdl_DelayPrecise",
    "globalSdl_HasClipboardText",
    "globalSdl_HasClipboardData",
    "globalSdl_SetClipboardBytes",
    "globalSdl_GetClipboardData",
    "globalSdl_SetClipboardText",
    "globalSdl_GetClipboardText",
    "globalSdl_Free",
    "globalSdl_GetError",
    "globalSdl_GetDisplays",
    "globalSdl_GetPrimaryDisplay",
    "globalSdl_GetDisplayForPoint",
    "globalSdl_GetDisplayContentScale",
    "globalSdl_GetDisplayBounds",
    "globalSdl_GetDisplayUsableBounds",
    "globalSdl_GetDesktopDisplayMode",
    "globalSdl_GetCurrentDisplayMode",
    "globalSdl_GetFullscreenDisplayModes",
    "globalSdl_GetClosestFullscreenDisplayMode",
    "globalSdl_GetCurrentVideoDriver",
    "globalSdl_CreateProperties",
    "globalSdl_DestroyProperties",
    "globalSdl_GetWindowProperties",
    "globalSdl_GetPointerProperty",
    "globalSdl_SetStringProperty",
    "globalSdl_SetNumberProperty",
    "globalSdl_SetBooleanProperty",
    "globalSdl_GetBooleanProperty",
    "globalSdl_CreateWindowWithProperties",
    "globalSdl_GetDisplayForWindow",
    "globalSdl_SetWindowFullscreenMode",
    "globalSdl_CreateWindow",
    "globalSdl_CreateStartupWindow",
    "globalSdl_DestroyWindow",
    "globalSdl_SetHint",
    "globalSdl_GetWindowPosition",
    "globalSdl_SetWindowTitle",
    "globalSdl_ShowWindow",
    "globalSdl_HideWindow",
    "globalSdl_MinimizeWindow",
    "globalSdl_MaximizeWindow",
    "globalSdl_RestoreWindow",
    "globalSdl_RaiseWindow",
    "globalSdl_GetWindowSize",
    "globalSdl_GetWindowPixelDensity",
    "globalSdl_SetWindowMinimumSize",
    "globalSdl_SetWindowMaximumSize",
    "globalSdl_SetWindowAlwaysOnTop",
    "globalSdl_SetWindowOpacity",
    "globalSdl_SetWindowAspectRatio",
    "globalSdl_SetWindowParent",
    "globalSdl_SetWindowModal",
    "globalSdl_FlashWindow",
    "globalSdl_SetWindowProgressState",
    "globalSdl_SetWindowProgressValue",
    "globalSdl_SetWindowSize",
    "globalSdl_GetWindowSizeInPixels",
    "globalSdl_GetWindowFlags",
    "globalSdl_GetWindowDisplayScale",
    "globalSdl_SetWindowPosition",
    "globalSdl_SetWindowBordered",
    "globalSdl_SetWindowResizable",
    "globalSdl_SetWindowFullscreen",
    "globalSdl_SyncWindow",
    "globalSdl_CreatePopupWindow",
    "globalSdl_InitSubSystem",
    "globalSdl_QuitSubSystem",
    "globalSdl_AddGamepadMappingsFromFile",
    "globalSdl_SetJoystickEventsEnabled",
    "globalSdl_SetGamepadEventsEnabled",
    "globalSdl_DisableScreenSaver",
    "globalSdl_EnableScreenSaver",
    "globalSdl_CreateSystemCursor",
    "globalSdl_CreateColorCursor",
    "globalSdl_DestroyCursor",
    "globalSdl_SetCursor",
    "globalSdl_ShowCursor",
    "globalSdl_HideCursor",
    "globalSdl_OpenGamepad",
    "globalSdl_GetGamepadFromID",
    "globalSdl_CloseGamepad",
    "globalSdl_SetGamepadSensorEnabled",
    "globalSdl_GetGamepadName",
    "globalSdl_GetRealGamepadType",
    "globalSdl_SetGamepadLED",
    "globalSdl_RumbleGamepad",
    "globalSdl_RumbleGamepadTriggers",
    "globalSdl_GamepadHasSensor",
    "globalSdl_GetGamepadSensorData",
    "globalSdl_PollEvent",
    "globalSdl_AddEventWatch",
    "globalSdl_RemoveEventWatch",
    "globalSdl_GetWindowFromEvent",
    "globalSdl_SetWindowHitTest",
    "globalSdl_GetMouseState",
    "globalSdl_GetGlobalMouseState",
    "globalSdl_CaptureMouse",
    "globalSdl_GetMouseFocus",
    "globalSdl_GetKeyboardFocus",
    "globalSdl_SetWindowRelativeMouseMode",
    "globalSdl_WarpMouseInWindow",
    "globalSdl_GetModState",
    "globalSdl_GetKeyFromScancode",
    "globalSdl_GetKeyName",
    "globalSdl_SetModState",
    "globalSdl_GetWindowRelativeMouseMode",
    "globalSdl_StopTextInput",
    "globalSdl_ClearComposition",
    "globalSdl_SetTextInputArea",
    "globalSdl_StartTextInput",
    "globalSdl_CreateSurfaceFrom",
    "globalSdl_DestroySurface",
    "globalSdl_SetWindowIcon",
    "globalSdl_WindowHasSurface",
    "globalSdl_DestroyWindowSurface",
    "globalSdl_FillWindowColor",
    "globalSdl_PresentWindowPixels",
    "globalSdl_ShowOpenFolderDialogAt",
    "globalSdl_ShowOpenFileDialog",
    "globalSdl_ShowSaveFileDialog",
    "globalSdl_GetPathDriveType",
    "globalSdl_SetWindowExternalDropTarget",
    "globalSdl_BeginExternalDrag",
    "globalSdl_SetWindowMouseTransparent",
    "globalSdl_SetWindowCanMaximize",
    "globalSdl_SetWindowHasShadow",
    "globalSdl_SetWindowRoundedCorners",
    "globalSdl_SendWindowToBack",
    "globalSdl_RaiseWindowWithoutFocus",
    "globalSdl_SetWindowInTaskbar",
    "globalSdl_SetWindowCanClose",
    "globalSdl_SetWindowTaskbarOverlayIcon",
];

pub fn table() -> [usize; 3153] { [
    debug_error as *const () as usize,
    s1 as *const () as usize,
    s2 as *const () as usize,
    s3 as *const () as usize,
    s4 as *const () as usize,
    s5 as *const () as usize,
    s6 as *const () as usize,
    s7 as *const () as usize,
    s8 as *const () as usize,
    s9 as *const () as usize,
    s10 as *const () as usize,
    s11 as *const () as usize,
    s12 as *const () as usize,
    s13 as *const () as usize,
    s14 as *const () as usize,
    s15 as *const () as usize,
    s16 as *const () as usize,
    s17 as *const () as usize,
    s18 as *const () as usize,
    s19 as *const () as usize,
    s20 as *const () as usize,
    s21 as *const () as usize,
    s22 as *const () as usize,
    s23 as *const () as usize,
    s24 as *const () as usize,
    s25 as *const () as usize,
    s26 as *const () as usize,
    s27 as *const () as usize,
    s28 as *const () as usize,
    s29 as *const () as usize,
    s30 as *const () as usize,
    s31 as *const () as usize,
    s32 as *const () as usize,
    s33 as *const () as usize,
    s34 as *const () as usize,
    s35 as *const () as usize,
    s36 as *const () as usize,
    s37 as *const () as usize,
    s38 as *const () as usize,
    s39 as *const () as usize,
    s40 as *const () as usize,
    s41 as *const () as usize,
    s42 as *const () as usize,
    s43 as *const () as usize,
    s44 as *const () as usize,
    s45 as *const () as usize,
    s46 as *const () as usize,
    s47 as *const () as usize,
    s48 as *const () as usize,
    s49 as *const () as usize,
    s50 as *const () as usize,
    s51 as *const () as usize,
    s52 as *const () as usize,
    s53 as *const () as usize,
    s54 as *const () as usize,
    s55 as *const () as usize,
    s56 as *const () as usize,
    s57 as *const () as usize,
    s58 as *const () as usize,
    s59 as *const () as usize,
    s60 as *const () as usize,
    s61 as *const () as usize,
    s62 as *const () as usize,
    s63 as *const () as usize,
    s64 as *const () as usize,
    s65 as *const () as usize,
    s66 as *const () as usize,
    s67 as *const () as usize,
    s68 as *const () as usize,
    s69 as *const () as usize,
    s70 as *const () as usize,
    s71 as *const () as usize,
    s72 as *const () as usize,
    s73 as *const () as usize,
    s74 as *const () as usize,
    s75 as *const () as usize,
    s76 as *const () as usize,
    s77 as *const () as usize,
    s78 as *const () as usize,
    s79 as *const () as usize,
    s80 as *const () as usize,
    s81 as *const () as usize,
    s82 as *const () as usize,
    s83 as *const () as usize,
    s84 as *const () as usize,
    s85 as *const () as usize,
    s86 as *const () as usize,
    s87 as *const () as usize,
    s88 as *const () as usize,
    s89 as *const () as usize,
    s90 as *const () as usize,
    s91 as *const () as usize,
    s92 as *const () as usize,
    s93 as *const () as usize,
    s94 as *const () as usize,
    s95 as *const () as usize,
    s96 as *const () as usize,
    s97 as *const () as usize,
    s98 as *const () as usize,
    s99 as *const () as usize,
    s100 as *const () as usize,
    s101 as *const () as usize,
    s102 as *const () as usize,
    s103 as *const () as usize,
    s104 as *const () as usize,
    s105 as *const () as usize,
    s106 as *const () as usize,
    s107 as *const () as usize,
    s108 as *const () as usize,
    s109 as *const () as usize,
    s110 as *const () as usize,
    s111 as *const () as usize,
    s112 as *const () as usize,
    s113 as *const () as usize,
    s114 as *const () as usize,
    s115 as *const () as usize,
    s116 as *const () as usize,
    s117 as *const () as usize,
    s118 as *const () as usize,
    s119 as *const () as usize,
    s120 as *const () as usize,
    s121 as *const () as usize,
    s122 as *const () as usize,
    s123 as *const () as usize,
    s124 as *const () as usize,
    s125 as *const () as usize,
    s126 as *const () as usize,
    s127 as *const () as usize,
    s128 as *const () as usize,
    s129 as *const () as usize,
    s130 as *const () as usize,
    s131 as *const () as usize,
    s132 as *const () as usize,
    s133 as *const () as usize,
    s134 as *const () as usize,
    s135 as *const () as usize,
    s136 as *const () as usize,
    s137 as *const () as usize,
    s138 as *const () as usize,
    s139 as *const () as usize,
    s140 as *const () as usize,
    s141 as *const () as usize,
    s142 as *const () as usize,
    s143 as *const () as usize,
    s144 as *const () as usize,
    s145 as *const () as usize,
    s146 as *const () as usize,
    s147 as *const () as usize,
    s148 as *const () as usize,
    s149 as *const () as usize,
    s150 as *const () as usize,
    s151 as *const () as usize,
    s152 as *const () as usize,
    s153 as *const () as usize,
    s154 as *const () as usize,
    s155 as *const () as usize,
    s156 as *const () as usize,
    s157 as *const () as usize,
    s158 as *const () as usize,
    s159 as *const () as usize,
    s160 as *const () as usize,
    s161 as *const () as usize,
    s162 as *const () as usize,
    s163 as *const () as usize,
    s164 as *const () as usize,
    s165 as *const () as usize,
    s166 as *const () as usize,
    s167 as *const () as usize,
    s168 as *const () as usize,
    s169 as *const () as usize,
    s170 as *const () as usize,
    s171 as *const () as usize,
    s172 as *const () as usize,
    s173 as *const () as usize,
    s174 as *const () as usize,
    s175 as *const () as usize,
    s176 as *const () as usize,
    s177 as *const () as usize,
    s178 as *const () as usize,
    s179 as *const () as usize,
    s180 as *const () as usize,
    s181 as *const () as usize,
    s182 as *const () as usize,
    s183 as *const () as usize,
    s184 as *const () as usize,
    s185 as *const () as usize,
    s186 as *const () as usize,
    s187 as *const () as usize,
    s188 as *const () as usize,
    s189 as *const () as usize,
    s190 as *const () as usize,
    s191 as *const () as usize,
    s192 as *const () as usize,
    s193 as *const () as usize,
    s194 as *const () as usize,
    s195 as *const () as usize,
    s196 as *const () as usize,
    s197 as *const () as usize,
    s198 as *const () as usize,
    s199 as *const () as usize,
    s200 as *const () as usize,
    s201 as *const () as usize,
    s202 as *const () as usize,
    s203 as *const () as usize,
    s204 as *const () as usize,
    s205 as *const () as usize,
    s206 as *const () as usize,
    s207 as *const () as usize,
    s208 as *const () as usize,
    s209 as *const () as usize,
    s210 as *const () as usize,
    s211 as *const () as usize,
    s212 as *const () as usize,
    s213 as *const () as usize,
    s214 as *const () as usize,
    s215 as *const () as usize,
    s216 as *const () as usize,
    s217 as *const () as usize,
    s218 as *const () as usize,
    s219 as *const () as usize,
    s220 as *const () as usize,
    s221 as *const () as usize,
    s222 as *const () as usize,
    s223 as *const () as usize,
    s224 as *const () as usize,
    s225 as *const () as usize,
    s226 as *const () as usize,
    s227 as *const () as usize,
    s228 as *const () as usize,
    s229 as *const () as usize,
    s230 as *const () as usize,
    s231 as *const () as usize,
    s232 as *const () as usize,
    s233 as *const () as usize,
    s234 as *const () as usize,
    s235 as *const () as usize,
    s236 as *const () as usize,
    s237 as *const () as usize,
    s238 as *const () as usize,
    s239 as *const () as usize,
    s240 as *const () as usize,
    s241 as *const () as usize,
    s242 as *const () as usize,
    s243 as *const () as usize,
    s244 as *const () as usize,
    s245 as *const () as usize,
    s246 as *const () as usize,
    s247 as *const () as usize,
    s248 as *const () as usize,
    s249 as *const () as usize,
    s250 as *const () as usize,
    s251 as *const () as usize,
    s252 as *const () as usize,
    s253 as *const () as usize,
    s254 as *const () as usize,
    s255 as *const () as usize,
    s256 as *const () as usize,
    s257 as *const () as usize,
    s258 as *const () as usize,
    s259 as *const () as usize,
    s260 as *const () as usize,
    s261 as *const () as usize,
    s262 as *const () as usize,
    s263 as *const () as usize,
    s264 as *const () as usize,
    s265 as *const () as usize,
    s266 as *const () as usize,
    s267 as *const () as usize,
    s268 as *const () as usize,
    s269 as *const () as usize,
    s270 as *const () as usize,
    s271 as *const () as usize,
    s272 as *const () as usize,
    s273 as *const () as usize,
    s274 as *const () as usize,
    s275 as *const () as usize,
    s276 as *const () as usize,
    s277 as *const () as usize,
    s278 as *const () as usize,
    s279 as *const () as usize,
    s280 as *const () as usize,
    s281 as *const () as usize,
    s282 as *const () as usize,
    s283 as *const () as usize,
    s284 as *const () as usize,
    s285 as *const () as usize,
    s286 as *const () as usize,
    s287 as *const () as usize,
    s288 as *const () as usize,
    s289 as *const () as usize,
    s290 as *const () as usize,
    s291 as *const () as usize,
    s292 as *const () as usize,
    s293 as *const () as usize,
    s294 as *const () as usize,
    s295 as *const () as usize,
    s296 as *const () as usize,
    s297 as *const () as usize,
    s298 as *const () as usize,
    s299 as *const () as usize,
    s300 as *const () as usize,
    s301 as *const () as usize,
    s302 as *const () as usize,
    s303 as *const () as usize,
    s304 as *const () as usize,
    s305 as *const () as usize,
    s306 as *const () as usize,
    s307 as *const () as usize,
    s308 as *const () as usize,
    s309 as *const () as usize,
    s310 as *const () as usize,
    s311 as *const () as usize,
    s312 as *const () as usize,
    s313 as *const () as usize,
    s314 as *const () as usize,
    s315 as *const () as usize,
    s316 as *const () as usize,
    s317 as *const () as usize,
    s318 as *const () as usize,
    s319 as *const () as usize,
    s320 as *const () as usize,
    s321 as *const () as usize,
    s322 as *const () as usize,
    s323 as *const () as usize,
    s324 as *const () as usize,
    s325 as *const () as usize,
    s326 as *const () as usize,
    s327 as *const () as usize,
    s328 as *const () as usize,
    s329 as *const () as usize,
    s330 as *const () as usize,
    s331 as *const () as usize,
    s332 as *const () as usize,
    s333 as *const () as usize,
    s334 as *const () as usize,
    s335 as *const () as usize,
    s336 as *const () as usize,
    s337 as *const () as usize,
    s338 as *const () as usize,
    s339 as *const () as usize,
    s340 as *const () as usize,
    s341 as *const () as usize,
    s342 as *const () as usize,
    s343 as *const () as usize,
    s344 as *const () as usize,
    s345 as *const () as usize,
    s346 as *const () as usize,
    s347 as *const () as usize,
    s348 as *const () as usize,
    s349 as *const () as usize,
    s350 as *const () as usize,
    s351 as *const () as usize,
    s352 as *const () as usize,
    s353 as *const () as usize,
    s354 as *const () as usize,
    s355 as *const () as usize,
    s356 as *const () as usize,
    s357 as *const () as usize,
    s358 as *const () as usize,
    s359 as *const () as usize,
    s360 as *const () as usize,
    s361 as *const () as usize,
    s362 as *const () as usize,
    s363 as *const () as usize,
    s364 as *const () as usize,
    s365 as *const () as usize,
    s366 as *const () as usize,
    s367 as *const () as usize,
    s368 as *const () as usize,
    s369 as *const () as usize,
    s370 as *const () as usize,
    s371 as *const () as usize,
    s372 as *const () as usize,
    s373 as *const () as usize,
    s374 as *const () as usize,
    s375 as *const () as usize,
    s376 as *const () as usize,
    s377 as *const () as usize,
    s378 as *const () as usize,
    s379 as *const () as usize,
    s380 as *const () as usize,
    s381 as *const () as usize,
    s382 as *const () as usize,
    s383 as *const () as usize,
    s384 as *const () as usize,
    s385 as *const () as usize,
    s386 as *const () as usize,
    s387 as *const () as usize,
    s388 as *const () as usize,
    s389 as *const () as usize,
    s390 as *const () as usize,
    s391 as *const () as usize,
    s392 as *const () as usize,
    s393 as *const () as usize,
    s394 as *const () as usize,
    s395 as *const () as usize,
    s396 as *const () as usize,
    s397 as *const () as usize,
    s398 as *const () as usize,
    s399 as *const () as usize,
    s400 as *const () as usize,
    s401 as *const () as usize,
    s402 as *const () as usize,
    s403 as *const () as usize,
    s404 as *const () as usize,
    s405 as *const () as usize,
    s406 as *const () as usize,
    s407 as *const () as usize,
    s408 as *const () as usize,
    s409 as *const () as usize,
    s410 as *const () as usize,
    s411 as *const () as usize,
    s412 as *const () as usize,
    s413 as *const () as usize,
    s414 as *const () as usize,
    s415 as *const () as usize,
    s416 as *const () as usize,
    s417 as *const () as usize,
    s418 as *const () as usize,
    s419 as *const () as usize,
    s420 as *const () as usize,
    s421 as *const () as usize,
    s422 as *const () as usize,
    s423 as *const () as usize,
    s424 as *const () as usize,
    s425 as *const () as usize,
    s426 as *const () as usize,
    s427 as *const () as usize,
    s428 as *const () as usize,
    s429 as *const () as usize,
    s430 as *const () as usize,
    s431 as *const () as usize,
    s432 as *const () as usize,
    s433 as *const () as usize,
    s434 as *const () as usize,
    s435 as *const () as usize,
    s436 as *const () as usize,
    s437 as *const () as usize,
    s438 as *const () as usize,
    s439 as *const () as usize,
    s440 as *const () as usize,
    s441 as *const () as usize,
    s442 as *const () as usize,
    s443 as *const () as usize,
    s444 as *const () as usize,
    s445 as *const () as usize,
    s446 as *const () as usize,
    s447 as *const () as usize,
    s448 as *const () as usize,
    s449 as *const () as usize,
    s450 as *const () as usize,
    s451 as *const () as usize,
    s452 as *const () as usize,
    s453 as *const () as usize,
    s454 as *const () as usize,
    s455 as *const () as usize,
    s456 as *const () as usize,
    s457 as *const () as usize,
    s458 as *const () as usize,
    s459 as *const () as usize,
    s460 as *const () as usize,
    s461 as *const () as usize,
    s462 as *const () as usize,
    s463 as *const () as usize,
    s464 as *const () as usize,
    s465 as *const () as usize,
    s466 as *const () as usize,
    s467 as *const () as usize,
    s468 as *const () as usize,
    s469 as *const () as usize,
    s470 as *const () as usize,
    s471 as *const () as usize,
    s472 as *const () as usize,
    s473 as *const () as usize,
    s474 as *const () as usize,
    s475 as *const () as usize,
    s476 as *const () as usize,
    s477 as *const () as usize,
    s478 as *const () as usize,
    s479 as *const () as usize,
    s480 as *const () as usize,
    s481 as *const () as usize,
    s482 as *const () as usize,
    s483 as *const () as usize,
    s484 as *const () as usize,
    s485 as *const () as usize,
    s486 as *const () as usize,
    s487 as *const () as usize,
    s488 as *const () as usize,
    s489 as *const () as usize,
    s490 as *const () as usize,
    s491 as *const () as usize,
    s492 as *const () as usize,
    s493 as *const () as usize,
    s494 as *const () as usize,
    s495 as *const () as usize,
    s496 as *const () as usize,
    s497 as *const () as usize,
    s498 as *const () as usize,
    s499 as *const () as usize,
    s500 as *const () as usize,
    s501 as *const () as usize,
    s502 as *const () as usize,
    s503 as *const () as usize,
    s504 as *const () as usize,
    s505 as *const () as usize,
    s506 as *const () as usize,
    s507 as *const () as usize,
    s508 as *const () as usize,
    s509 as *const () as usize,
    s510 as *const () as usize,
    s511 as *const () as usize,
    s512 as *const () as usize,
    s513 as *const () as usize,
    s514 as *const () as usize,
    s515 as *const () as usize,
    s516 as *const () as usize,
    s517 as *const () as usize,
    s518 as *const () as usize,
    s519 as *const () as usize,
    s520 as *const () as usize,
    s521 as *const () as usize,
    s522 as *const () as usize,
    s523 as *const () as usize,
    s524 as *const () as usize,
    s525 as *const () as usize,
    s526 as *const () as usize,
    s527 as *const () as usize,
    s528 as *const () as usize,
    s529 as *const () as usize,
    s530 as *const () as usize,
    s531 as *const () as usize,
    s532 as *const () as usize,
    s533 as *const () as usize,
    s534 as *const () as usize,
    s535 as *const () as usize,
    s536 as *const () as usize,
    s537 as *const () as usize,
    s538 as *const () as usize,
    s539 as *const () as usize,
    s540 as *const () as usize,
    s541 as *const () as usize,
    s542 as *const () as usize,
    s543 as *const () as usize,
    s544 as *const () as usize,
    s545 as *const () as usize,
    s546 as *const () as usize,
    s547 as *const () as usize,
    s548 as *const () as usize,
    s549 as *const () as usize,
    s550 as *const () as usize,
    s551 as *const () as usize,
    s552 as *const () as usize,
    s553 as *const () as usize,
    s554 as *const () as usize,
    s555 as *const () as usize,
    s556 as *const () as usize,
    s557 as *const () as usize,
    s558 as *const () as usize,
    s559 as *const () as usize,
    s560 as *const () as usize,
    s561 as *const () as usize,
    s562 as *const () as usize,
    s563 as *const () as usize,
    s564 as *const () as usize,
    s565 as *const () as usize,
    s566 as *const () as usize,
    s567 as *const () as usize,
    s568 as *const () as usize,
    s569 as *const () as usize,
    s570 as *const () as usize,
    s571 as *const () as usize,
    s572 as *const () as usize,
    s573 as *const () as usize,
    s574 as *const () as usize,
    s575 as *const () as usize,
    s576 as *const () as usize,
    s577 as *const () as usize,
    s578 as *const () as usize,
    s579 as *const () as usize,
    s580 as *const () as usize,
    s581 as *const () as usize,
    s582 as *const () as usize,
    s583 as *const () as usize,
    s584 as *const () as usize,
    s585 as *const () as usize,
    s586 as *const () as usize,
    s587 as *const () as usize,
    s588 as *const () as usize,
    s589 as *const () as usize,
    s590 as *const () as usize,
    s591 as *const () as usize,
    s592 as *const () as usize,
    s593 as *const () as usize,
    s594 as *const () as usize,
    s595 as *const () as usize,
    s596 as *const () as usize,
    s597 as *const () as usize,
    s598 as *const () as usize,
    s599 as *const () as usize,
    s600 as *const () as usize,
    s601 as *const () as usize,
    s602 as *const () as usize,
    s603 as *const () as usize,
    s604 as *const () as usize,
    s605 as *const () as usize,
    s606 as *const () as usize,
    s607 as *const () as usize,
    s608 as *const () as usize,
    s609 as *const () as usize,
    s610 as *const () as usize,
    s611 as *const () as usize,
    s612 as *const () as usize,
    s613 as *const () as usize,
    s614 as *const () as usize,
    s615 as *const () as usize,
    s616 as *const () as usize,
    s617 as *const () as usize,
    s618 as *const () as usize,
    s619 as *const () as usize,
    s620 as *const () as usize,
    s621 as *const () as usize,
    s622 as *const () as usize,
    s623 as *const () as usize,
    s624 as *const () as usize,
    s625 as *const () as usize,
    s626 as *const () as usize,
    s627 as *const () as usize,
    s628 as *const () as usize,
    s629 as *const () as usize,
    s630 as *const () as usize,
    s631 as *const () as usize,
    s632 as *const () as usize,
    s633 as *const () as usize,
    s634 as *const () as usize,
    s635 as *const () as usize,
    s636 as *const () as usize,
    s637 as *const () as usize,
    s638 as *const () as usize,
    s639 as *const () as usize,
    s640 as *const () as usize,
    s641 as *const () as usize,
    s642 as *const () as usize,
    s643 as *const () as usize,
    s644 as *const () as usize,
    s645 as *const () as usize,
    s646 as *const () as usize,
    s647 as *const () as usize,
    s648 as *const () as usize,
    s649 as *const () as usize,
    s650 as *const () as usize,
    s651 as *const () as usize,
    s652 as *const () as usize,
    s653 as *const () as usize,
    s654 as *const () as usize,
    s655 as *const () as usize,
    s656 as *const () as usize,
    s657 as *const () as usize,
    s658 as *const () as usize,
    s659 as *const () as usize,
    s660 as *const () as usize,
    s661 as *const () as usize,
    s662 as *const () as usize,
    s663 as *const () as usize,
    s664 as *const () as usize,
    s665 as *const () as usize,
    s666 as *const () as usize,
    s667 as *const () as usize,
    s668 as *const () as usize,
    s669 as *const () as usize,
    s670 as *const () as usize,
    s671 as *const () as usize,
    s672 as *const () as usize,
    s673 as *const () as usize,
    s674 as *const () as usize,
    s675 as *const () as usize,
    s676 as *const () as usize,
    s677 as *const () as usize,
    s678 as *const () as usize,
    s679 as *const () as usize,
    s680 as *const () as usize,
    s681 as *const () as usize,
    s682 as *const () as usize,
    s683 as *const () as usize,
    s684 as *const () as usize,
    s685 as *const () as usize,
    s686 as *const () as usize,
    s687 as *const () as usize,
    s688 as *const () as usize,
    s689 as *const () as usize,
    s690 as *const () as usize,
    s691 as *const () as usize,
    s692 as *const () as usize,
    s693 as *const () as usize,
    s694 as *const () as usize,
    s695 as *const () as usize,
    s696 as *const () as usize,
    s697 as *const () as usize,
    s698 as *const () as usize,
    s699 as *const () as usize,
    s700 as *const () as usize,
    s701 as *const () as usize,
    s702 as *const () as usize,
    s703 as *const () as usize,
    s704 as *const () as usize,
    s705 as *const () as usize,
    s706 as *const () as usize,
    s707 as *const () as usize,
    s708 as *const () as usize,
    s709 as *const () as usize,
    s710 as *const () as usize,
    s711 as *const () as usize,
    s712 as *const () as usize,
    s713 as *const () as usize,
    s714 as *const () as usize,
    s715 as *const () as usize,
    s716 as *const () as usize,
    s717 as *const () as usize,
    s718 as *const () as usize,
    s719 as *const () as usize,
    s720 as *const () as usize,
    s721 as *const () as usize,
    s722 as *const () as usize,
    s723 as *const () as usize,
    s724 as *const () as usize,
    s725 as *const () as usize,
    s726 as *const () as usize,
    s727 as *const () as usize,
    s728 as *const () as usize,
    s729 as *const () as usize,
    s730 as *const () as usize,
    s731 as *const () as usize,
    s732 as *const () as usize,
    s733 as *const () as usize,
    s734 as *const () as usize,
    s735 as *const () as usize,
    s736 as *const () as usize,
    s737 as *const () as usize,
    s738 as *const () as usize,
    s739 as *const () as usize,
    s740 as *const () as usize,
    s741 as *const () as usize,
    s742 as *const () as usize,
    s743 as *const () as usize,
    s744 as *const () as usize,
    s745 as *const () as usize,
    s746 as *const () as usize,
    s747 as *const () as usize,
    s748 as *const () as usize,
    s749 as *const () as usize,
    s750 as *const () as usize,
    s751 as *const () as usize,
    s752 as *const () as usize,
    s753 as *const () as usize,
    s754 as *const () as usize,
    s755 as *const () as usize,
    s756 as *const () as usize,
    s757 as *const () as usize,
    s758 as *const () as usize,
    s759 as *const () as usize,
    s760 as *const () as usize,
    s761 as *const () as usize,
    s762 as *const () as usize,
    s763 as *const () as usize,
    s764 as *const () as usize,
    s765 as *const () as usize,
    s766 as *const () as usize,
    s767 as *const () as usize,
    s768 as *const () as usize,
    s769 as *const () as usize,
    s770 as *const () as usize,
    s771 as *const () as usize,
    s772 as *const () as usize,
    s773 as *const () as usize,
    s774 as *const () as usize,
    s775 as *const () as usize,
    s776 as *const () as usize,
    s777 as *const () as usize,
    s778 as *const () as usize,
    s779 as *const () as usize,
    s780 as *const () as usize,
    s781 as *const () as usize,
    s782 as *const () as usize,
    s783 as *const () as usize,
    s784 as *const () as usize,
    s785 as *const () as usize,
    s786 as *const () as usize,
    s787 as *const () as usize,
    s788 as *const () as usize,
    s789 as *const () as usize,
    s790 as *const () as usize,
    s791 as *const () as usize,
    s792 as *const () as usize,
    s793 as *const () as usize,
    s794 as *const () as usize,
    s795 as *const () as usize,
    s796 as *const () as usize,
    s797 as *const () as usize,
    s798 as *const () as usize,
    s799 as *const () as usize,
    s800 as *const () as usize,
    s801 as *const () as usize,
    s802 as *const () as usize,
    s803 as *const () as usize,
    s804 as *const () as usize,
    s805 as *const () as usize,
    s806 as *const () as usize,
    s807 as *const () as usize,
    s808 as *const () as usize,
    s809 as *const () as usize,
    s810 as *const () as usize,
    s811 as *const () as usize,
    s812 as *const () as usize,
    s813 as *const () as usize,
    s814 as *const () as usize,
    s815 as *const () as usize,
    s816 as *const () as usize,
    s817 as *const () as usize,
    s818 as *const () as usize,
    s819 as *const () as usize,
    s820 as *const () as usize,
    s821 as *const () as usize,
    s822 as *const () as usize,
    s823 as *const () as usize,
    s824 as *const () as usize,
    s825 as *const () as usize,
    s826 as *const () as usize,
    s827 as *const () as usize,
    s828 as *const () as usize,
    s829 as *const () as usize,
    s830 as *const () as usize,
    s831 as *const () as usize,
    s832 as *const () as usize,
    s833 as *const () as usize,
    s834 as *const () as usize,
    s835 as *const () as usize,
    s836 as *const () as usize,
    s837 as *const () as usize,
    s838 as *const () as usize,
    s839 as *const () as usize,
    s840 as *const () as usize,
    s841 as *const () as usize,
    s842 as *const () as usize,
    s843 as *const () as usize,
    s844 as *const () as usize,
    s845 as *const () as usize,
    s846 as *const () as usize,
    s847 as *const () as usize,
    s848 as *const () as usize,
    s849 as *const () as usize,
    s850 as *const () as usize,
    s851 as *const () as usize,
    s852 as *const () as usize,
    s853 as *const () as usize,
    s854 as *const () as usize,
    s855 as *const () as usize,
    s856 as *const () as usize,
    s857 as *const () as usize,
    s858 as *const () as usize,
    s859 as *const () as usize,
    s860 as *const () as usize,
    s861 as *const () as usize,
    s862 as *const () as usize,
    s863 as *const () as usize,
    s864 as *const () as usize,
    s865 as *const () as usize,
    s866 as *const () as usize,
    s867 as *const () as usize,
    s868 as *const () as usize,
    s869 as *const () as usize,
    s870 as *const () as usize,
    s871 as *const () as usize,
    s872 as *const () as usize,
    s873 as *const () as usize,
    s874 as *const () as usize,
    s875 as *const () as usize,
    s876 as *const () as usize,
    s877 as *const () as usize,
    s878 as *const () as usize,
    s879 as *const () as usize,
    s880 as *const () as usize,
    s881 as *const () as usize,
    s882 as *const () as usize,
    s883 as *const () as usize,
    s884 as *const () as usize,
    s885 as *const () as usize,
    s886 as *const () as usize,
    s887 as *const () as usize,
    s888 as *const () as usize,
    s889 as *const () as usize,
    s890 as *const () as usize,
    s891 as *const () as usize,
    s892 as *const () as usize,
    s893 as *const () as usize,
    s894 as *const () as usize,
    s895 as *const () as usize,
    s896 as *const () as usize,
    s897 as *const () as usize,
    s898 as *const () as usize,
    s899 as *const () as usize,
    s900 as *const () as usize,
    s901 as *const () as usize,
    s902 as *const () as usize,
    s903 as *const () as usize,
    s904 as *const () as usize,
    s905 as *const () as usize,
    s906 as *const () as usize,
    s907 as *const () as usize,
    s908 as *const () as usize,
    s909 as *const () as usize,
    s910 as *const () as usize,
    s911 as *const () as usize,
    s912 as *const () as usize,
    s913 as *const () as usize,
    s914 as *const () as usize,
    s915 as *const () as usize,
    s916 as *const () as usize,
    s917 as *const () as usize,
    s918 as *const () as usize,
    s919 as *const () as usize,
    s920 as *const () as usize,
    s921 as *const () as usize,
    s922 as *const () as usize,
    s923 as *const () as usize,
    s924 as *const () as usize,
    s925 as *const () as usize,
    s926 as *const () as usize,
    s927 as *const () as usize,
    s928 as *const () as usize,
    s929 as *const () as usize,
    s930 as *const () as usize,
    s931 as *const () as usize,
    s932 as *const () as usize,
    s933 as *const () as usize,
    s934 as *const () as usize,
    s935 as *const () as usize,
    s936 as *const () as usize,
    s937 as *const () as usize,
    s938 as *const () as usize,
    s939 as *const () as usize,
    s940 as *const () as usize,
    s941 as *const () as usize,
    s942 as *const () as usize,
    s943 as *const () as usize,
    s944 as *const () as usize,
    s945 as *const () as usize,
    s946 as *const () as usize,
    s947 as *const () as usize,
    s948 as *const () as usize,
    s949 as *const () as usize,
    s950 as *const () as usize,
    s951 as *const () as usize,
    s952 as *const () as usize,
    s953 as *const () as usize,
    s954 as *const () as usize,
    s955 as *const () as usize,
    s956 as *const () as usize,
    s957 as *const () as usize,
    s958 as *const () as usize,
    s959 as *const () as usize,
    s960 as *const () as usize,
    s961 as *const () as usize,
    s962 as *const () as usize,
    s963 as *const () as usize,
    s964 as *const () as usize,
    s965 as *const () as usize,
    s966 as *const () as usize,
    s967 as *const () as usize,
    s968 as *const () as usize,
    s969 as *const () as usize,
    s970 as *const () as usize,
    s971 as *const () as usize,
    s972 as *const () as usize,
    s973 as *const () as usize,
    s974 as *const () as usize,
    s975 as *const () as usize,
    s976 as *const () as usize,
    s977 as *const () as usize,
    s978 as *const () as usize,
    s979 as *const () as usize,
    s980 as *const () as usize,
    s981 as *const () as usize,
    s982 as *const () as usize,
    s983 as *const () as usize,
    s984 as *const () as usize,
    s985 as *const () as usize,
    s986 as *const () as usize,
    s987 as *const () as usize,
    s988 as *const () as usize,
    s989 as *const () as usize,
    s990 as *const () as usize,
    s991 as *const () as usize,
    s992 as *const () as usize,
    s993 as *const () as usize,
    s994 as *const () as usize,
    s995 as *const () as usize,
    s996 as *const () as usize,
    s997 as *const () as usize,
    s998 as *const () as usize,
    s999 as *const () as usize,
    s1000 as *const () as usize,
    s1001 as *const () as usize,
    s1002 as *const () as usize,
    s1003 as *const () as usize,
    s1004 as *const () as usize,
    s1005 as *const () as usize,
    s1006 as *const () as usize,
    s1007 as *const () as usize,
    s1008 as *const () as usize,
    s1009 as *const () as usize,
    s1010 as *const () as usize,
    s1011 as *const () as usize,
    s1012 as *const () as usize,
    s1013 as *const () as usize,
    s1014 as *const () as usize,
    s1015 as *const () as usize,
    s1016 as *const () as usize,
    s1017 as *const () as usize,
    s1018 as *const () as usize,
    s1019 as *const () as usize,
    s1020 as *const () as usize,
    s1021 as *const () as usize,
    s1022 as *const () as usize,
    s1023 as *const () as usize,
    s1024 as *const () as usize,
    s1025 as *const () as usize,
    s1026 as *const () as usize,
    s1027 as *const () as usize,
    s1028 as *const () as usize,
    s1029 as *const () as usize,
    s1030 as *const () as usize,
    s1031 as *const () as usize,
    s1032 as *const () as usize,
    s1033 as *const () as usize,
    s1034 as *const () as usize,
    s1035 as *const () as usize,
    s1036 as *const () as usize,
    s1037 as *const () as usize,
    s1038 as *const () as usize,
    s1039 as *const () as usize,
    s1040 as *const () as usize,
    s1041 as *const () as usize,
    s1042 as *const () as usize,
    s1043 as *const () as usize,
    s1044 as *const () as usize,
    s1045 as *const () as usize,
    s1046 as *const () as usize,
    s1047 as *const () as usize,
    s1048 as *const () as usize,
    s1049 as *const () as usize,
    s1050 as *const () as usize,
    s1051 as *const () as usize,
    s1052 as *const () as usize,
    s1053 as *const () as usize,
    s1054 as *const () as usize,
    s1055 as *const () as usize,
    s1056 as *const () as usize,
    s1057 as *const () as usize,
    s1058 as *const () as usize,
    s1059 as *const () as usize,
    s1060 as *const () as usize,
    s1061 as *const () as usize,
    s1062 as *const () as usize,
    s1063 as *const () as usize,
    s1064 as *const () as usize,
    s1065 as *const () as usize,
    s1066 as *const () as usize,
    s1067 as *const () as usize,
    s1068 as *const () as usize,
    s1069 as *const () as usize,
    s1070 as *const () as usize,
    s1071 as *const () as usize,
    s1072 as *const () as usize,
    s1073 as *const () as usize,
    s1074 as *const () as usize,
    s1075 as *const () as usize,
    s1076 as *const () as usize,
    s1077 as *const () as usize,
    s1078 as *const () as usize,
    s1079 as *const () as usize,
    s1080 as *const () as usize,
    s1081 as *const () as usize,
    s1082 as *const () as usize,
    s1083 as *const () as usize,
    s1084 as *const () as usize,
    s1085 as *const () as usize,
    s1086 as *const () as usize,
    s1087 as *const () as usize,
    s1088 as *const () as usize,
    s1089 as *const () as usize,
    s1090 as *const () as usize,
    s1091 as *const () as usize,
    s1092 as *const () as usize,
    s1093 as *const () as usize,
    s1094 as *const () as usize,
    s1095 as *const () as usize,
    s1096 as *const () as usize,
    s1097 as *const () as usize,
    s1098 as *const () as usize,
    s1099 as *const () as usize,
    s1100 as *const () as usize,
    s1101 as *const () as usize,
    s1102 as *const () as usize,
    s1103 as *const () as usize,
    s1104 as *const () as usize,
    s1105 as *const () as usize,
    s1106 as *const () as usize,
    s1107 as *const () as usize,
    s1108 as *const () as usize,
    s1109 as *const () as usize,
    s1110 as *const () as usize,
    s1111 as *const () as usize,
    s1112 as *const () as usize,
    s1113 as *const () as usize,
    s1114 as *const () as usize,
    s1115 as *const () as usize,
    s1116 as *const () as usize,
    s1117 as *const () as usize,
    s1118 as *const () as usize,
    s1119 as *const () as usize,
    s1120 as *const () as usize,
    s1121 as *const () as usize,
    s1122 as *const () as usize,
    s1123 as *const () as usize,
    s1124 as *const () as usize,
    s1125 as *const () as usize,
    s1126 as *const () as usize,
    s1127 as *const () as usize,
    s1128 as *const () as usize,
    s1129 as *const () as usize,
    s1130 as *const () as usize,
    s1131 as *const () as usize,
    s1132 as *const () as usize,
    s1133 as *const () as usize,
    s1134 as *const () as usize,
    s1135 as *const () as usize,
    s1136 as *const () as usize,
    s1137 as *const () as usize,
    s1138 as *const () as usize,
    s1139 as *const () as usize,
    s1140 as *const () as usize,
    s1141 as *const () as usize,
    s1142 as *const () as usize,
    s1143 as *const () as usize,
    s1144 as *const () as usize,
    s1145 as *const () as usize,
    s1146 as *const () as usize,
    s1147 as *const () as usize,
    s1148 as *const () as usize,
    s1149 as *const () as usize,
    s1150 as *const () as usize,
    s1151 as *const () as usize,
    s1152 as *const () as usize,
    s1153 as *const () as usize,
    s1154 as *const () as usize,
    s1155 as *const () as usize,
    s1156 as *const () as usize,
    s1157 as *const () as usize,
    s1158 as *const () as usize,
    s1159 as *const () as usize,
    s1160 as *const () as usize,
    s1161 as *const () as usize,
    s1162 as *const () as usize,
    s1163 as *const () as usize,
    s1164 as *const () as usize,
    s1165 as *const () as usize,
    s1166 as *const () as usize,
    s1167 as *const () as usize,
    s1168 as *const () as usize,
    s1169 as *const () as usize,
    s1170 as *const () as usize,
    s1171 as *const () as usize,
    s1172 as *const () as usize,
    s1173 as *const () as usize,
    s1174 as *const () as usize,
    s1175 as *const () as usize,
    s1176 as *const () as usize,
    s1177 as *const () as usize,
    s1178 as *const () as usize,
    s1179 as *const () as usize,
    s1180 as *const () as usize,
    s1181 as *const () as usize,
    s1182 as *const () as usize,
    s1183 as *const () as usize,
    s1184 as *const () as usize,
    s1185 as *const () as usize,
    s1186 as *const () as usize,
    s1187 as *const () as usize,
    s1188 as *const () as usize,
    s1189 as *const () as usize,
    s1190 as *const () as usize,
    s1191 as *const () as usize,
    s1192 as *const () as usize,
    s1193 as *const () as usize,
    s1194 as *const () as usize,
    s1195 as *const () as usize,
    s1196 as *const () as usize,
    s1197 as *const () as usize,
    s1198 as *const () as usize,
    s1199 as *const () as usize,
    s1200 as *const () as usize,
    s1201 as *const () as usize,
    s1202 as *const () as usize,
    s1203 as *const () as usize,
    s1204 as *const () as usize,
    s1205 as *const () as usize,
    s1206 as *const () as usize,
    s1207 as *const () as usize,
    s1208 as *const () as usize,
    s1209 as *const () as usize,
    s1210 as *const () as usize,
    s1211 as *const () as usize,
    s1212 as *const () as usize,
    s1213 as *const () as usize,
    s1214 as *const () as usize,
    s1215 as *const () as usize,
    s1216 as *const () as usize,
    s1217 as *const () as usize,
    s1218 as *const () as usize,
    s1219 as *const () as usize,
    s1220 as *const () as usize,
    s1221 as *const () as usize,
    s1222 as *const () as usize,
    s1223 as *const () as usize,
    s1224 as *const () as usize,
    s1225 as *const () as usize,
    s1226 as *const () as usize,
    s1227 as *const () as usize,
    s1228 as *const () as usize,
    s1229 as *const () as usize,
    s1230 as *const () as usize,
    s1231 as *const () as usize,
    s1232 as *const () as usize,
    s1233 as *const () as usize,
    s1234 as *const () as usize,
    s1235 as *const () as usize,
    s1236 as *const () as usize,
    s1237 as *const () as usize,
    s1238 as *const () as usize,
    s1239 as *const () as usize,
    s1240 as *const () as usize,
    s1241 as *const () as usize,
    s1242 as *const () as usize,
    s1243 as *const () as usize,
    s1244 as *const () as usize,
    s1245 as *const () as usize,
    s1246 as *const () as usize,
    s1247 as *const () as usize,
    s1248 as *const () as usize,
    s1249 as *const () as usize,
    s1250 as *const () as usize,
    s1251 as *const () as usize,
    s1252 as *const () as usize,
    s1253 as *const () as usize,
    s1254 as *const () as usize,
    s1255 as *const () as usize,
    s1256 as *const () as usize,
    s1257 as *const () as usize,
    s1258 as *const () as usize,
    s1259 as *const () as usize,
    s1260 as *const () as usize,
    s1261 as *const () as usize,
    s1262 as *const () as usize,
    s1263 as *const () as usize,
    s1264 as *const () as usize,
    s1265 as *const () as usize,
    s1266 as *const () as usize,
    s1267 as *const () as usize,
    s1268 as *const () as usize,
    s1269 as *const () as usize,
    s1270 as *const () as usize,
    s1271 as *const () as usize,
    s1272 as *const () as usize,
    s1273 as *const () as usize,
    s1274 as *const () as usize,
    s1275 as *const () as usize,
    s1276 as *const () as usize,
    s1277 as *const () as usize,
    s1278 as *const () as usize,
    s1279 as *const () as usize,
    s1280 as *const () as usize,
    s1281 as *const () as usize,
    s1282 as *const () as usize,
    s1283 as *const () as usize,
    s1284 as *const () as usize,
    s1285 as *const () as usize,
    s1286 as *const () as usize,
    s1287 as *const () as usize,
    s1288 as *const () as usize,
    s1289 as *const () as usize,
    s1290 as *const () as usize,
    s1291 as *const () as usize,
    s1292 as *const () as usize,
    s1293 as *const () as usize,
    s1294 as *const () as usize,
    s1295 as *const () as usize,
    s1296 as *const () as usize,
    s1297 as *const () as usize,
    s1298 as *const () as usize,
    s1299 as *const () as usize,
    s1300 as *const () as usize,
    s1301 as *const () as usize,
    s1302 as *const () as usize,
    s1303 as *const () as usize,
    s1304 as *const () as usize,
    s1305 as *const () as usize,
    s1306 as *const () as usize,
    s1307 as *const () as usize,
    s1308 as *const () as usize,
    s1309 as *const () as usize,
    s1310 as *const () as usize,
    s1311 as *const () as usize,
    s1312 as *const () as usize,
    s1313 as *const () as usize,
    s1314 as *const () as usize,
    s1315 as *const () as usize,
    s1316 as *const () as usize,
    s1317 as *const () as usize,
    s1318 as *const () as usize,
    s1319 as *const () as usize,
    s1320 as *const () as usize,
    s1321 as *const () as usize,
    s1322 as *const () as usize,
    s1323 as *const () as usize,
    s1324 as *const () as usize,
    s1325 as *const () as usize,
    s1326 as *const () as usize,
    s1327 as *const () as usize,
    s1328 as *const () as usize,
    s1329 as *const () as usize,
    s1330 as *const () as usize,
    s1331 as *const () as usize,
    s1332 as *const () as usize,
    s1333 as *const () as usize,
    s1334 as *const () as usize,
    s1335 as *const () as usize,
    s1336 as *const () as usize,
    s1337 as *const () as usize,
    s1338 as *const () as usize,
    s1339 as *const () as usize,
    s1340 as *const () as usize,
    s1341 as *const () as usize,
    s1342 as *const () as usize,
    s1343 as *const () as usize,
    s1344 as *const () as usize,
    s1345 as *const () as usize,
    s1346 as *const () as usize,
    s1347 as *const () as usize,
    s1348 as *const () as usize,
    s1349 as *const () as usize,
    s1350 as *const () as usize,
    s1351 as *const () as usize,
    s1352 as *const () as usize,
    s1353 as *const () as usize,
    s1354 as *const () as usize,
    s1355 as *const () as usize,
    s1356 as *const () as usize,
    s1357 as *const () as usize,
    s1358 as *const () as usize,
    s1359 as *const () as usize,
    s1360 as *const () as usize,
    s1361 as *const () as usize,
    s1362 as *const () as usize,
    s1363 as *const () as usize,
    s1364 as *const () as usize,
    s1365 as *const () as usize,
    s1366 as *const () as usize,
    s1367 as *const () as usize,
    s1368 as *const () as usize,
    s1369 as *const () as usize,
    s1370 as *const () as usize,
    s1371 as *const () as usize,
    s1372 as *const () as usize,
    s1373 as *const () as usize,
    s1374 as *const () as usize,
    s1375 as *const () as usize,
    s1376 as *const () as usize,
    s1377 as *const () as usize,
    s1378 as *const () as usize,
    s1379 as *const () as usize,
    s1380 as *const () as usize,
    s1381 as *const () as usize,
    s1382 as *const () as usize,
    s1383 as *const () as usize,
    s1384 as *const () as usize,
    s1385 as *const () as usize,
    s1386 as *const () as usize,
    s1387 as *const () as usize,
    s1388 as *const () as usize,
    s1389 as *const () as usize,
    s1390 as *const () as usize,
    s1391 as *const () as usize,
    s1392 as *const () as usize,
    s1393 as *const () as usize,
    s1394 as *const () as usize,
    s1395 as *const () as usize,
    s1396 as *const () as usize,
    s1397 as *const () as usize,
    s1398 as *const () as usize,
    s1399 as *const () as usize,
    s1400 as *const () as usize,
    s1401 as *const () as usize,
    s1402 as *const () as usize,
    s1403 as *const () as usize,
    s1404 as *const () as usize,
    s1405 as *const () as usize,
    s1406 as *const () as usize,
    s1407 as *const () as usize,
    s1408 as *const () as usize,
    s1409 as *const () as usize,
    s1410 as *const () as usize,
    s1411 as *const () as usize,
    s1412 as *const () as usize,
    s1413 as *const () as usize,
    s1414 as *const () as usize,
    s1415 as *const () as usize,
    s1416 as *const () as usize,
    s1417 as *const () as usize,
    s1418 as *const () as usize,
    s1419 as *const () as usize,
    s1420 as *const () as usize,
    s1421 as *const () as usize,
    s1422 as *const () as usize,
    s1423 as *const () as usize,
    s1424 as *const () as usize,
    s1425 as *const () as usize,
    s1426 as *const () as usize,
    s1427 as *const () as usize,
    s1428 as *const () as usize,
    s1429 as *const () as usize,
    s1430 as *const () as usize,
    s1431 as *const () as usize,
    s1432 as *const () as usize,
    s1433 as *const () as usize,
    s1434 as *const () as usize,
    s1435 as *const () as usize,
    s1436 as *const () as usize,
    s1437 as *const () as usize,
    s1438 as *const () as usize,
    s1439 as *const () as usize,
    s1440 as *const () as usize,
    s1441 as *const () as usize,
    s1442 as *const () as usize,
    s1443 as *const () as usize,
    s1444 as *const () as usize,
    s1445 as *const () as usize,
    s1446 as *const () as usize,
    s1447 as *const () as usize,
    s1448 as *const () as usize,
    s1449 as *const () as usize,
    s1450 as *const () as usize,
    s1451 as *const () as usize,
    s1452 as *const () as usize,
    s1453 as *const () as usize,
    s1454 as *const () as usize,
    s1455 as *const () as usize,
    s1456 as *const () as usize,
    s1457 as *const () as usize,
    s1458 as *const () as usize,
    s1459 as *const () as usize,
    s1460 as *const () as usize,
    s1461 as *const () as usize,
    s1462 as *const () as usize,
    s1463 as *const () as usize,
    s1464 as *const () as usize,
    s1465 as *const () as usize,
    s1466 as *const () as usize,
    s1467 as *const () as usize,
    s1468 as *const () as usize,
    s1469 as *const () as usize,
    s1470 as *const () as usize,
    s1471 as *const () as usize,
    s1472 as *const () as usize,
    s1473 as *const () as usize,
    s1474 as *const () as usize,
    s1475 as *const () as usize,
    s1476 as *const () as usize,
    s1477 as *const () as usize,
    s1478 as *const () as usize,
    s1479 as *const () as usize,
    s1480 as *const () as usize,
    s1481 as *const () as usize,
    s1482 as *const () as usize,
    s1483 as *const () as usize,
    s1484 as *const () as usize,
    s1485 as *const () as usize,
    s1486 as *const () as usize,
    s1487 as *const () as usize,
    s1488 as *const () as usize,
    s1489 as *const () as usize,
    s1490 as *const () as usize,
    s1491 as *const () as usize,
    s1492 as *const () as usize,
    s1493 as *const () as usize,
    s1494 as *const () as usize,
    s1495 as *const () as usize,
    s1496 as *const () as usize,
    s1497 as *const () as usize,
    s1498 as *const () as usize,
    s1499 as *const () as usize,
    s1500 as *const () as usize,
    s1501 as *const () as usize,
    s1502 as *const () as usize,
    s1503 as *const () as usize,
    s1504 as *const () as usize,
    s1505 as *const () as usize,
    s1506 as *const () as usize,
    s1507 as *const () as usize,
    s1508 as *const () as usize,
    s1509 as *const () as usize,
    s1510 as *const () as usize,
    s1511 as *const () as usize,
    s1512 as *const () as usize,
    s1513 as *const () as usize,
    s1514 as *const () as usize,
    s1515 as *const () as usize,
    s1516 as *const () as usize,
    s1517 as *const () as usize,
    s1518 as *const () as usize,
    s1519 as *const () as usize,
    s1520 as *const () as usize,
    s1521 as *const () as usize,
    s1522 as *const () as usize,
    s1523 as *const () as usize,
    s1524 as *const () as usize,
    s1525 as *const () as usize,
    s1526 as *const () as usize,
    s1527 as *const () as usize,
    s1528 as *const () as usize,
    s1529 as *const () as usize,
    s1530 as *const () as usize,
    s1531 as *const () as usize,
    s1532 as *const () as usize,
    s1533 as *const () as usize,
    s1534 as *const () as usize,
    s1535 as *const () as usize,
    s1536 as *const () as usize,
    s1537 as *const () as usize,
    s1538 as *const () as usize,
    s1539 as *const () as usize,
    s1540 as *const () as usize,
    s1541 as *const () as usize,
    s1542 as *const () as usize,
    s1543 as *const () as usize,
    s1544 as *const () as usize,
    s1545 as *const () as usize,
    s1546 as *const () as usize,
    s1547 as *const () as usize,
    s1548 as *const () as usize,
    s1549 as *const () as usize,
    s1550 as *const () as usize,
    s1551 as *const () as usize,
    s1552 as *const () as usize,
    s1553 as *const () as usize,
    s1554 as *const () as usize,
    s1555 as *const () as usize,
    s1556 as *const () as usize,
    s1557 as *const () as usize,
    s1558 as *const () as usize,
    s1559 as *const () as usize,
    s1560 as *const () as usize,
    s1561 as *const () as usize,
    s1562 as *const () as usize,
    s1563 as *const () as usize,
    s1564 as *const () as usize,
    s1565 as *const () as usize,
    s1566 as *const () as usize,
    s1567 as *const () as usize,
    s1568 as *const () as usize,
    s1569 as *const () as usize,
    s1570 as *const () as usize,
    s1571 as *const () as usize,
    s1572 as *const () as usize,
    s1573 as *const () as usize,
    s1574 as *const () as usize,
    s1575 as *const () as usize,
    s1576 as *const () as usize,
    s1577 as *const () as usize,
    s1578 as *const () as usize,
    s1579 as *const () as usize,
    s1580 as *const () as usize,
    s1581 as *const () as usize,
    s1582 as *const () as usize,
    s1583 as *const () as usize,
    s1584 as *const () as usize,
    s1585 as *const () as usize,
    s1586 as *const () as usize,
    s1587 as *const () as usize,
    s1588 as *const () as usize,
    s1589 as *const () as usize,
    s1590 as *const () as usize,
    s1591 as *const () as usize,
    s1592 as *const () as usize,
    s1593 as *const () as usize,
    s1594 as *const () as usize,
    s1595 as *const () as usize,
    s1596 as *const () as usize,
    s1597 as *const () as usize,
    s1598 as *const () as usize,
    s1599 as *const () as usize,
    s1600 as *const () as usize,
    s1601 as *const () as usize,
    s1602 as *const () as usize,
    s1603 as *const () as usize,
    s1604 as *const () as usize,
    s1605 as *const () as usize,
    s1606 as *const () as usize,
    s1607 as *const () as usize,
    s1608 as *const () as usize,
    s1609 as *const () as usize,
    s1610 as *const () as usize,
    s1611 as *const () as usize,
    s1612 as *const () as usize,
    s1613 as *const () as usize,
    s1614 as *const () as usize,
    s1615 as *const () as usize,
    s1616 as *const () as usize,
    s1617 as *const () as usize,
    s1618 as *const () as usize,
    s1619 as *const () as usize,
    s1620 as *const () as usize,
    s1621 as *const () as usize,
    s1622 as *const () as usize,
    s1623 as *const () as usize,
    s1624 as *const () as usize,
    s1625 as *const () as usize,
    s1626 as *const () as usize,
    s1627 as *const () as usize,
    s1628 as *const () as usize,
    s1629 as *const () as usize,
    s1630 as *const () as usize,
    s1631 as *const () as usize,
    s1632 as *const () as usize,
    s1633 as *const () as usize,
    s1634 as *const () as usize,
    s1635 as *const () as usize,
    s1636 as *const () as usize,
    s1637 as *const () as usize,
    s1638 as *const () as usize,
    s1639 as *const () as usize,
    s1640 as *const () as usize,
    s1641 as *const () as usize,
    s1642 as *const () as usize,
    s1643 as *const () as usize,
    s1644 as *const () as usize,
    s1645 as *const () as usize,
    s1646 as *const () as usize,
    s1647 as *const () as usize,
    s1648 as *const () as usize,
    s1649 as *const () as usize,
    s1650 as *const () as usize,
    s1651 as *const () as usize,
    s1652 as *const () as usize,
    s1653 as *const () as usize,
    s1654 as *const () as usize,
    s1655 as *const () as usize,
    s1656 as *const () as usize,
    s1657 as *const () as usize,
    s1658 as *const () as usize,
    s1659 as *const () as usize,
    s1660 as *const () as usize,
    s1661 as *const () as usize,
    s1662 as *const () as usize,
    s1663 as *const () as usize,
    s1664 as *const () as usize,
    s1665 as *const () as usize,
    s1666 as *const () as usize,
    s1667 as *const () as usize,
    s1668 as *const () as usize,
    s1669 as *const () as usize,
    s1670 as *const () as usize,
    s1671 as *const () as usize,
    s1672 as *const () as usize,
    s1673 as *const () as usize,
    s1674 as *const () as usize,
    s1675 as *const () as usize,
    s1676 as *const () as usize,
    s1677 as *const () as usize,
    s1678 as *const () as usize,
    s1679 as *const () as usize,
    s1680 as *const () as usize,
    s1681 as *const () as usize,
    s1682 as *const () as usize,
    s1683 as *const () as usize,
    s1684 as *const () as usize,
    s1685 as *const () as usize,
    s1686 as *const () as usize,
    s1687 as *const () as usize,
    s1688 as *const () as usize,
    s1689 as *const () as usize,
    s1690 as *const () as usize,
    s1691 as *const () as usize,
    s1692 as *const () as usize,
    s1693 as *const () as usize,
    s1694 as *const () as usize,
    s1695 as *const () as usize,
    s1696 as *const () as usize,
    s1697 as *const () as usize,
    s1698 as *const () as usize,
    s1699 as *const () as usize,
    s1700 as *const () as usize,
    s1701 as *const () as usize,
    s1702 as *const () as usize,
    s1703 as *const () as usize,
    s1704 as *const () as usize,
    s1705 as *const () as usize,
    s1706 as *const () as usize,
    s1707 as *const () as usize,
    s1708 as *const () as usize,
    s1709 as *const () as usize,
    s1710 as *const () as usize,
    s1711 as *const () as usize,
    s1712 as *const () as usize,
    s1713 as *const () as usize,
    s1714 as *const () as usize,
    s1715 as *const () as usize,
    s1716 as *const () as usize,
    s1717 as *const () as usize,
    s1718 as *const () as usize,
    s1719 as *const () as usize,
    s1720 as *const () as usize,
    s1721 as *const () as usize,
    s1722 as *const () as usize,
    s1723 as *const () as usize,
    s1724 as *const () as usize,
    s1725 as *const () as usize,
    s1726 as *const () as usize,
    s1727 as *const () as usize,
    s1728 as *const () as usize,
    s1729 as *const () as usize,
    s1730 as *const () as usize,
    s1731 as *const () as usize,
    s1732 as *const () as usize,
    s1733 as *const () as usize,
    s1734 as *const () as usize,
    s1735 as *const () as usize,
    s1736 as *const () as usize,
    s1737 as *const () as usize,
    s1738 as *const () as usize,
    s1739 as *const () as usize,
    s1740 as *const () as usize,
    s1741 as *const () as usize,
    s1742 as *const () as usize,
    s1743 as *const () as usize,
    s1744 as *const () as usize,
    s1745 as *const () as usize,
    s1746 as *const () as usize,
    s1747 as *const () as usize,
    s1748 as *const () as usize,
    s1749 as *const () as usize,
    s1750 as *const () as usize,
    s1751 as *const () as usize,
    s1752 as *const () as usize,
    s1753 as *const () as usize,
    s1754 as *const () as usize,
    s1755 as *const () as usize,
    s1756 as *const () as usize,
    s1757 as *const () as usize,
    s1758 as *const () as usize,
    s1759 as *const () as usize,
    s1760 as *const () as usize,
    s1761 as *const () as usize,
    s1762 as *const () as usize,
    s1763 as *const () as usize,
    s1764 as *const () as usize,
    s1765 as *const () as usize,
    s1766 as *const () as usize,
    s1767 as *const () as usize,
    s1768 as *const () as usize,
    s1769 as *const () as usize,
    s1770 as *const () as usize,
    s1771 as *const () as usize,
    s1772 as *const () as usize,
    s1773 as *const () as usize,
    s1774 as *const () as usize,
    s1775 as *const () as usize,
    s1776 as *const () as usize,
    s1777 as *const () as usize,
    s1778 as *const () as usize,
    s1779 as *const () as usize,
    s1780 as *const () as usize,
    s1781 as *const () as usize,
    s1782 as *const () as usize,
    s1783 as *const () as usize,
    s1784 as *const () as usize,
    s1785 as *const () as usize,
    s1786 as *const () as usize,
    s1787 as *const () as usize,
    s1788 as *const () as usize,
    s1789 as *const () as usize,
    s1790 as *const () as usize,
    s1791 as *const () as usize,
    s1792 as *const () as usize,
    s1793 as *const () as usize,
    s1794 as *const () as usize,
    s1795 as *const () as usize,
    s1796 as *const () as usize,
    s1797 as *const () as usize,
    s1798 as *const () as usize,
    s1799 as *const () as usize,
    s1800 as *const () as usize,
    s1801 as *const () as usize,
    s1802 as *const () as usize,
    s1803 as *const () as usize,
    s1804 as *const () as usize,
    s1805 as *const () as usize,
    s1806 as *const () as usize,
    s1807 as *const () as usize,
    s1808 as *const () as usize,
    s1809 as *const () as usize,
    s1810 as *const () as usize,
    s1811 as *const () as usize,
    s1812 as *const () as usize,
    s1813 as *const () as usize,
    s1814 as *const () as usize,
    s1815 as *const () as usize,
    s1816 as *const () as usize,
    s1817 as *const () as usize,
    s1818 as *const () as usize,
    s1819 as *const () as usize,
    s1820 as *const () as usize,
    s1821 as *const () as usize,
    s1822 as *const () as usize,
    s1823 as *const () as usize,
    s1824 as *const () as usize,
    s1825 as *const () as usize,
    s1826 as *const () as usize,
    s1827 as *const () as usize,
    s1828 as *const () as usize,
    s1829 as *const () as usize,
    s1830 as *const () as usize,
    s1831 as *const () as usize,
    s1832 as *const () as usize,
    s1833 as *const () as usize,
    s1834 as *const () as usize,
    s1835 as *const () as usize,
    s1836 as *const () as usize,
    s1837 as *const () as usize,
    s1838 as *const () as usize,
    s1839 as *const () as usize,
    s1840 as *const () as usize,
    s1841 as *const () as usize,
    s1842 as *const () as usize,
    s1843 as *const () as usize,
    s1844 as *const () as usize,
    s1845 as *const () as usize,
    s1846 as *const () as usize,
    s1847 as *const () as usize,
    s1848 as *const () as usize,
    s1849 as *const () as usize,
    s1850 as *const () as usize,
    s1851 as *const () as usize,
    s1852 as *const () as usize,
    s1853 as *const () as usize,
    s1854 as *const () as usize,
    s1855 as *const () as usize,
    s1856 as *const () as usize,
    s1857 as *const () as usize,
    s1858 as *const () as usize,
    s1859 as *const () as usize,
    s1860 as *const () as usize,
    s1861 as *const () as usize,
    s1862 as *const () as usize,
    s1863 as *const () as usize,
    s1864 as *const () as usize,
    s1865 as *const () as usize,
    s1866 as *const () as usize,
    s1867 as *const () as usize,
    s1868 as *const () as usize,
    s1869 as *const () as usize,
    s1870 as *const () as usize,
    s1871 as *const () as usize,
    s1872 as *const () as usize,
    s1873 as *const () as usize,
    s1874 as *const () as usize,
    s1875 as *const () as usize,
    s1876 as *const () as usize,
    s1877 as *const () as usize,
    s1878 as *const () as usize,
    s1879 as *const () as usize,
    s1880 as *const () as usize,
    s1881 as *const () as usize,
    s1882 as *const () as usize,
    s1883 as *const () as usize,
    s1884 as *const () as usize,
    s1885 as *const () as usize,
    s1886 as *const () as usize,
    s1887 as *const () as usize,
    s1888 as *const () as usize,
    s1889 as *const () as usize,
    s1890 as *const () as usize,
    s1891 as *const () as usize,
    s1892 as *const () as usize,
    s1893 as *const () as usize,
    s1894 as *const () as usize,
    s1895 as *const () as usize,
    s1896 as *const () as usize,
    s1897 as *const () as usize,
    s1898 as *const () as usize,
    s1899 as *const () as usize,
    s1900 as *const () as usize,
    s1901 as *const () as usize,
    s1902 as *const () as usize,
    s1903 as *const () as usize,
    s1904 as *const () as usize,
    s1905 as *const () as usize,
    s1906 as *const () as usize,
    s1907 as *const () as usize,
    s1908 as *const () as usize,
    s1909 as *const () as usize,
    s1910 as *const () as usize,
    s1911 as *const () as usize,
    s1912 as *const () as usize,
    s1913 as *const () as usize,
    s1914 as *const () as usize,
    s1915 as *const () as usize,
    s1916 as *const () as usize,
    s1917 as *const () as usize,
    s1918 as *const () as usize,
    s1919 as *const () as usize,
    s1920 as *const () as usize,
    s1921 as *const () as usize,
    s1922 as *const () as usize,
    s1923 as *const () as usize,
    s1924 as *const () as usize,
    s1925 as *const () as usize,
    s1926 as *const () as usize,
    s1927 as *const () as usize,
    s1928 as *const () as usize,
    s1929 as *const () as usize,
    s1930 as *const () as usize,
    s1931 as *const () as usize,
    s1932 as *const () as usize,
    s1933 as *const () as usize,
    s1934 as *const () as usize,
    s1935 as *const () as usize,
    s1936 as *const () as usize,
    s1937 as *const () as usize,
    s1938 as *const () as usize,
    s1939 as *const () as usize,
    s1940 as *const () as usize,
    s1941 as *const () as usize,
    s1942 as *const () as usize,
    s1943 as *const () as usize,
    s1944 as *const () as usize,
    s1945 as *const () as usize,
    s1946 as *const () as usize,
    s1947 as *const () as usize,
    s1948 as *const () as usize,
    s1949 as *const () as usize,
    s1950 as *const () as usize,
    s1951 as *const () as usize,
    s1952 as *const () as usize,
    s1953 as *const () as usize,
    s1954 as *const () as usize,
    s1955 as *const () as usize,
    s1956 as *const () as usize,
    s1957 as *const () as usize,
    s1958 as *const () as usize,
    s1959 as *const () as usize,
    s1960 as *const () as usize,
    s1961 as *const () as usize,
    s1962 as *const () as usize,
    s1963 as *const () as usize,
    s1964 as *const () as usize,
    s1965 as *const () as usize,
    s1966 as *const () as usize,
    s1967 as *const () as usize,
    s1968 as *const () as usize,
    s1969 as *const () as usize,
    s1970 as *const () as usize,
    s1971 as *const () as usize,
    s1972 as *const () as usize,
    s1973 as *const () as usize,
    s1974 as *const () as usize,
    s1975 as *const () as usize,
    s1976 as *const () as usize,
    s1977 as *const () as usize,
    s1978 as *const () as usize,
    s1979 as *const () as usize,
    s1980 as *const () as usize,
    s1981 as *const () as usize,
    s1982 as *const () as usize,
    s1983 as *const () as usize,
    s1984 as *const () as usize,
    s1985 as *const () as usize,
    s1986 as *const () as usize,
    s1987 as *const () as usize,
    s1988 as *const () as usize,
    s1989 as *const () as usize,
    s1990 as *const () as usize,
    s1991 as *const () as usize,
    s1992 as *const () as usize,
    s1993 as *const () as usize,
    s1994 as *const () as usize,
    s1995 as *const () as usize,
    s1996 as *const () as usize,
    s1997 as *const () as usize,
    s1998 as *const () as usize,
    s1999 as *const () as usize,
    s2000 as *const () as usize,
    s2001 as *const () as usize,
    s2002 as *const () as usize,
    s2003 as *const () as usize,
    s2004 as *const () as usize,
    s2005 as *const () as usize,
    s2006 as *const () as usize,
    s2007 as *const () as usize,
    s2008 as *const () as usize,
    s2009 as *const () as usize,
    s2010 as *const () as usize,
    s2011 as *const () as usize,
    s2012 as *const () as usize,
    s2013 as *const () as usize,
    s2014 as *const () as usize,
    s2015 as *const () as usize,
    s2016 as *const () as usize,
    s2017 as *const () as usize,
    s2018 as *const () as usize,
    s2019 as *const () as usize,
    s2020 as *const () as usize,
    s2021 as *const () as usize,
    s2022 as *const () as usize,
    s2023 as *const () as usize,
    s2024 as *const () as usize,
    s2025 as *const () as usize,
    s2026 as *const () as usize,
    s2027 as *const () as usize,
    s2028 as *const () as usize,
    s2029 as *const () as usize,
    s2030 as *const () as usize,
    s2031 as *const () as usize,
    s2032 as *const () as usize,
    s2033 as *const () as usize,
    s2034 as *const () as usize,
    s2035 as *const () as usize,
    s2036 as *const () as usize,
    s2037 as *const () as usize,
    s2038 as *const () as usize,
    s2039 as *const () as usize,
    s2040 as *const () as usize,
    s2041 as *const () as usize,
    s2042 as *const () as usize,
    s2043 as *const () as usize,
    s2044 as *const () as usize,
    s2045 as *const () as usize,
    s2046 as *const () as usize,
    s2047 as *const () as usize,
    s2048 as *const () as usize,
    s2049 as *const () as usize,
    s2050 as *const () as usize,
    s2051 as *const () as usize,
    s2052 as *const () as usize,
    s2053 as *const () as usize,
    s2054 as *const () as usize,
    s2055 as *const () as usize,
    s2056 as *const () as usize,
    s2057 as *const () as usize,
    s2058 as *const () as usize,
    s2059 as *const () as usize,
    s2060 as *const () as usize,
    s2061 as *const () as usize,
    s2062 as *const () as usize,
    s2063 as *const () as usize,
    s2064 as *const () as usize,
    s2065 as *const () as usize,
    s2066 as *const () as usize,
    s2067 as *const () as usize,
    s2068 as *const () as usize,
    s2069 as *const () as usize,
    s2070 as *const () as usize,
    s2071 as *const () as usize,
    s2072 as *const () as usize,
    s2073 as *const () as usize,
    s2074 as *const () as usize,
    s2075 as *const () as usize,
    s2076 as *const () as usize,
    s2077 as *const () as usize,
    s2078 as *const () as usize,
    s2079 as *const () as usize,
    s2080 as *const () as usize,
    s2081 as *const () as usize,
    s2082 as *const () as usize,
    s2083 as *const () as usize,
    s2084 as *const () as usize,
    s2085 as *const () as usize,
    s2086 as *const () as usize,
    s2087 as *const () as usize,
    s2088 as *const () as usize,
    s2089 as *const () as usize,
    s2090 as *const () as usize,
    s2091 as *const () as usize,
    s2092 as *const () as usize,
    s2093 as *const () as usize,
    s2094 as *const () as usize,
    s2095 as *const () as usize,
    s2096 as *const () as usize,
    s2097 as *const () as usize,
    s2098 as *const () as usize,
    s2099 as *const () as usize,
    s2100 as *const () as usize,
    s2101 as *const () as usize,
    s2102 as *const () as usize,
    s2103 as *const () as usize,
    s2104 as *const () as usize,
    s2105 as *const () as usize,
    s2106 as *const () as usize,
    s2107 as *const () as usize,
    s2108 as *const () as usize,
    s2109 as *const () as usize,
    s2110 as *const () as usize,
    s2111 as *const () as usize,
    s2112 as *const () as usize,
    s2113 as *const () as usize,
    s2114 as *const () as usize,
    s2115 as *const () as usize,
    s2116 as *const () as usize,
    s2117 as *const () as usize,
    s2118 as *const () as usize,
    s2119 as *const () as usize,
    s2120 as *const () as usize,
    s2121 as *const () as usize,
    s2122 as *const () as usize,
    s2123 as *const () as usize,
    s2124 as *const () as usize,
    s2125 as *const () as usize,
    s2126 as *const () as usize,
    s2127 as *const () as usize,
    s2128 as *const () as usize,
    s2129 as *const () as usize,
    s2130 as *const () as usize,
    s2131 as *const () as usize,
    s2132 as *const () as usize,
    s2133 as *const () as usize,
    s2134 as *const () as usize,
    s2135 as *const () as usize,
    s2136 as *const () as usize,
    s2137 as *const () as usize,
    s2138 as *const () as usize,
    s2139 as *const () as usize,
    s2140 as *const () as usize,
    s2141 as *const () as usize,
    s2142 as *const () as usize,
    s2143 as *const () as usize,
    s2144 as *const () as usize,
    s2145 as *const () as usize,
    s2146 as *const () as usize,
    s2147 as *const () as usize,
    s2148 as *const () as usize,
    s2149 as *const () as usize,
    s2150 as *const () as usize,
    s2151 as *const () as usize,
    s2152 as *const () as usize,
    s2153 as *const () as usize,
    s2154 as *const () as usize,
    s2155 as *const () as usize,
    s2156 as *const () as usize,
    s2157 as *const () as usize,
    s2158 as *const () as usize,
    s2159 as *const () as usize,
    s2160 as *const () as usize,
    s2161 as *const () as usize,
    s2162 as *const () as usize,
    s2163 as *const () as usize,
    s2164 as *const () as usize,
    s2165 as *const () as usize,
    s2166 as *const () as usize,
    s2167 as *const () as usize,
    s2168 as *const () as usize,
    s2169 as *const () as usize,
    s2170 as *const () as usize,
    s2171 as *const () as usize,
    s2172 as *const () as usize,
    s2173 as *const () as usize,
    s2174 as *const () as usize,
    s2175 as *const () as usize,
    s2176 as *const () as usize,
    s2177 as *const () as usize,
    s2178 as *const () as usize,
    s2179 as *const () as usize,
    s2180 as *const () as usize,
    s2181 as *const () as usize,
    s2182 as *const () as usize,
    s2183 as *const () as usize,
    s2184 as *const () as usize,
    s2185 as *const () as usize,
    s2186 as *const () as usize,
    s2187 as *const () as usize,
    s2188 as *const () as usize,
    s2189 as *const () as usize,
    s2190 as *const () as usize,
    s2191 as *const () as usize,
    s2192 as *const () as usize,
    s2193 as *const () as usize,
    s2194 as *const () as usize,
    s2195 as *const () as usize,
    s2196 as *const () as usize,
    s2197 as *const () as usize,
    s2198 as *const () as usize,
    s2199 as *const () as usize,
    s2200 as *const () as usize,
    s2201 as *const () as usize,
    s2202 as *const () as usize,
    s2203 as *const () as usize,
    s2204 as *const () as usize,
    s2205 as *const () as usize,
    s2206 as *const () as usize,
    s2207 as *const () as usize,
    s2208 as *const () as usize,
    s2209 as *const () as usize,
    s2210 as *const () as usize,
    s2211 as *const () as usize,
    s2212 as *const () as usize,
    s2213 as *const () as usize,
    s2214 as *const () as usize,
    s2215 as *const () as usize,
    s2216 as *const () as usize,
    s2217 as *const () as usize,
    s2218 as *const () as usize,
    s2219 as *const () as usize,
    s2220 as *const () as usize,
    s2221 as *const () as usize,
    s2222 as *const () as usize,
    s2223 as *const () as usize,
    s2224 as *const () as usize,
    s2225 as *const () as usize,
    s2226 as *const () as usize,
    s2227 as *const () as usize,
    s2228 as *const () as usize,
    s2229 as *const () as usize,
    s2230 as *const () as usize,
    s2231 as *const () as usize,
    s2232 as *const () as usize,
    s2233 as *const () as usize,
    s2234 as *const () as usize,
    s2235 as *const () as usize,
    s2236 as *const () as usize,
    s2237 as *const () as usize,
    s2238 as *const () as usize,
    s2239 as *const () as usize,
    s2240 as *const () as usize,
    s2241 as *const () as usize,
    s2242 as *const () as usize,
    s2243 as *const () as usize,
    s2244 as *const () as usize,
    s2245 as *const () as usize,
    s2246 as *const () as usize,
    s2247 as *const () as usize,
    s2248 as *const () as usize,
    s2249 as *const () as usize,
    s2250 as *const () as usize,
    s2251 as *const () as usize,
    s2252 as *const () as usize,
    s2253 as *const () as usize,
    s2254 as *const () as usize,
    s2255 as *const () as usize,
    s2256 as *const () as usize,
    s2257 as *const () as usize,
    s2258 as *const () as usize,
    s2259 as *const () as usize,
    s2260 as *const () as usize,
    s2261 as *const () as usize,
    s2262 as *const () as usize,
    s2263 as *const () as usize,
    s2264 as *const () as usize,
    s2265 as *const () as usize,
    s2266 as *const () as usize,
    s2267 as *const () as usize,
    s2268 as *const () as usize,
    s2269 as *const () as usize,
    s2270 as *const () as usize,
    s2271 as *const () as usize,
    s2272 as *const () as usize,
    s2273 as *const () as usize,
    s2274 as *const () as usize,
    s2275 as *const () as usize,
    s2276 as *const () as usize,
    s2277 as *const () as usize,
    s2278 as *const () as usize,
    s2279 as *const () as usize,
    s2280 as *const () as usize,
    s2281 as *const () as usize,
    s2282 as *const () as usize,
    s2283 as *const () as usize,
    s2284 as *const () as usize,
    s2285 as *const () as usize,
    s2286 as *const () as usize,
    s2287 as *const () as usize,
    s2288 as *const () as usize,
    s2289 as *const () as usize,
    s2290 as *const () as usize,
    s2291 as *const () as usize,
    s2292 as *const () as usize,
    s2293 as *const () as usize,
    s2294 as *const () as usize,
    s2295 as *const () as usize,
    s2296 as *const () as usize,
    s2297 as *const () as usize,
    s2298 as *const () as usize,
    s2299 as *const () as usize,
    s2300 as *const () as usize,
    s2301 as *const () as usize,
    s2302 as *const () as usize,
    s2303 as *const () as usize,
    s2304 as *const () as usize,
    s2305 as *const () as usize,
    s2306 as *const () as usize,
    s2307 as *const () as usize,
    s2308 as *const () as usize,
    s2309 as *const () as usize,
    s2310 as *const () as usize,
    s2311 as *const () as usize,
    s2312 as *const () as usize,
    s2313 as *const () as usize,
    s2314 as *const () as usize,
    s2315 as *const () as usize,
    s2316 as *const () as usize,
    s2317 as *const () as usize,
    s2318 as *const () as usize,
    s2319 as *const () as usize,
    s2320 as *const () as usize,
    s2321 as *const () as usize,
    s2322 as *const () as usize,
    s2323 as *const () as usize,
    s2324 as *const () as usize,
    s2325 as *const () as usize,
    s2326 as *const () as usize,
    s2327 as *const () as usize,
    s2328 as *const () as usize,
    s2329 as *const () as usize,
    s2330 as *const () as usize,
    s2331 as *const () as usize,
    s2332 as *const () as usize,
    s2333 as *const () as usize,
    s2334 as *const () as usize,
    s2335 as *const () as usize,
    s2336 as *const () as usize,
    s2337 as *const () as usize,
    s2338 as *const () as usize,
    s2339 as *const () as usize,
    s2340 as *const () as usize,
    s2341 as *const () as usize,
    s2342 as *const () as usize,
    s2343 as *const () as usize,
    s2344 as *const () as usize,
    s2345 as *const () as usize,
    s2346 as *const () as usize,
    s2347 as *const () as usize,
    s2348 as *const () as usize,
    s2349 as *const () as usize,
    s2350 as *const () as usize,
    s2351 as *const () as usize,
    s2352 as *const () as usize,
    s2353 as *const () as usize,
    s2354 as *const () as usize,
    s2355 as *const () as usize,
    s2356 as *const () as usize,
    s2357 as *const () as usize,
    s2358 as *const () as usize,
    s2359 as *const () as usize,
    s2360 as *const () as usize,
    s2361 as *const () as usize,
    s2362 as *const () as usize,
    s2363 as *const () as usize,
    s2364 as *const () as usize,
    s2365 as *const () as usize,
    s2366 as *const () as usize,
    s2367 as *const () as usize,
    s2368 as *const () as usize,
    s2369 as *const () as usize,
    s2370 as *const () as usize,
    s2371 as *const () as usize,
    s2372 as *const () as usize,
    s2373 as *const () as usize,
    s2374 as *const () as usize,
    s2375 as *const () as usize,
    s2376 as *const () as usize,
    s2377 as *const () as usize,
    s2378 as *const () as usize,
    s2379 as *const () as usize,
    s2380 as *const () as usize,
    s2381 as *const () as usize,
    s2382 as *const () as usize,
    s2383 as *const () as usize,
    s2384 as *const () as usize,
    s2385 as *const () as usize,
    s2386 as *const () as usize,
    s2387 as *const () as usize,
    s2388 as *const () as usize,
    s2389 as *const () as usize,
    s2390 as *const () as usize,
    s2391 as *const () as usize,
    s2392 as *const () as usize,
    s2393 as *const () as usize,
    s2394 as *const () as usize,
    s2395 as *const () as usize,
    s2396 as *const () as usize,
    s2397 as *const () as usize,
    s2398 as *const () as usize,
    s2399 as *const () as usize,
    s2400 as *const () as usize,
    s2401 as *const () as usize,
    s2402 as *const () as usize,
    s2403 as *const () as usize,
    s2404 as *const () as usize,
    s2405 as *const () as usize,
    s2406 as *const () as usize,
    s2407 as *const () as usize,
    s2408 as *const () as usize,
    s2409 as *const () as usize,
    s2410 as *const () as usize,
    s2411 as *const () as usize,
    s2412 as *const () as usize,
    s2413 as *const () as usize,
    s2414 as *const () as usize,
    s2415 as *const () as usize,
    s2416 as *const () as usize,
    s2417 as *const () as usize,
    s2418 as *const () as usize,
    s2419 as *const () as usize,
    s2420 as *const () as usize,
    s2421 as *const () as usize,
    s2422 as *const () as usize,
    s2423 as *const () as usize,
    s2424 as *const () as usize,
    s2425 as *const () as usize,
    s2426 as *const () as usize,
    s2427 as *const () as usize,
    s2428 as *const () as usize,
    s2429 as *const () as usize,
    s2430 as *const () as usize,
    s2431 as *const () as usize,
    s2432 as *const () as usize,
    s2433 as *const () as usize,
    s2434 as *const () as usize,
    s2435 as *const () as usize,
    s2436 as *const () as usize,
    s2437 as *const () as usize,
    s2438 as *const () as usize,
    s2439 as *const () as usize,
    s2440 as *const () as usize,
    s2441 as *const () as usize,
    s2442 as *const () as usize,
    s2443 as *const () as usize,
    s2444 as *const () as usize,
    s2445 as *const () as usize,
    s2446 as *const () as usize,
    s2447 as *const () as usize,
    s2448 as *const () as usize,
    s2449 as *const () as usize,
    s2450 as *const () as usize,
    s2451 as *const () as usize,
    s2452 as *const () as usize,
    s2453 as *const () as usize,
    s2454 as *const () as usize,
    s2455 as *const () as usize,
    s2456 as *const () as usize,
    s2457 as *const () as usize,
    s2458 as *const () as usize,
    s2459 as *const () as usize,
    s2460 as *const () as usize,
    s2461 as *const () as usize,
    s2462 as *const () as usize,
    s2463 as *const () as usize,
    s2464 as *const () as usize,
    s2465 as *const () as usize,
    s2466 as *const () as usize,
    s2467 as *const () as usize,
    s2468 as *const () as usize,
    s2469 as *const () as usize,
    s2470 as *const () as usize,
    s2471 as *const () as usize,
    s2472 as *const () as usize,
    s2473 as *const () as usize,
    s2474 as *const () as usize,
    s2475 as *const () as usize,
    s2476 as *const () as usize,
    s2477 as *const () as usize,
    s2478 as *const () as usize,
    s2479 as *const () as usize,
    s2480 as *const () as usize,
    s2481 as *const () as usize,
    s2482 as *const () as usize,
    s2483 as *const () as usize,
    s2484 as *const () as usize,
    s2485 as *const () as usize,
    s2486 as *const () as usize,
    s2487 as *const () as usize,
    s2488 as *const () as usize,
    s2489 as *const () as usize,
    s2490 as *const () as usize,
    s2491 as *const () as usize,
    s2492 as *const () as usize,
    s2493 as *const () as usize,
    s2494 as *const () as usize,
    s2495 as *const () as usize,
    s2496 as *const () as usize,
    s2497 as *const () as usize,
    s2498 as *const () as usize,
    s2499 as *const () as usize,
    s2500 as *const () as usize,
    s2501 as *const () as usize,
    s2502 as *const () as usize,
    s2503 as *const () as usize,
    s2504 as *const () as usize,
    s2505 as *const () as usize,
    s2506 as *const () as usize,
    s2507 as *const () as usize,
    s2508 as *const () as usize,
    s2509 as *const () as usize,
    s2510 as *const () as usize,
    s2511 as *const () as usize,
    s2512 as *const () as usize,
    s2513 as *const () as usize,
    s2514 as *const () as usize,
    s2515 as *const () as usize,
    s2516 as *const () as usize,
    s2517 as *const () as usize,
    s2518 as *const () as usize,
    s2519 as *const () as usize,
    s2520 as *const () as usize,
    s2521 as *const () as usize,
    s2522 as *const () as usize,
    s2523 as *const () as usize,
    s2524 as *const () as usize,
    s2525 as *const () as usize,
    s2526 as *const () as usize,
    s2527 as *const () as usize,
    s2528 as *const () as usize,
    s2529 as *const () as usize,
    s2530 as *const () as usize,
    s2531 as *const () as usize,
    s2532 as *const () as usize,
    s2533 as *const () as usize,
    s2534 as *const () as usize,
    s2535 as *const () as usize,
    s2536 as *const () as usize,
    s2537 as *const () as usize,
    s2538 as *const () as usize,
    s2539 as *const () as usize,
    s2540 as *const () as usize,
    s2541 as *const () as usize,
    s2542 as *const () as usize,
    s2543 as *const () as usize,
    s2544 as *const () as usize,
    s2545 as *const () as usize,
    s2546 as *const () as usize,
    s2547 as *const () as usize,
    s2548 as *const () as usize,
    s2549 as *const () as usize,
    s2550 as *const () as usize,
    s2551 as *const () as usize,
    s2552 as *const () as usize,
    s2553 as *const () as usize,
    s2554 as *const () as usize,
    s2555 as *const () as usize,
    s2556 as *const () as usize,
    s2557 as *const () as usize,
    s2558 as *const () as usize,
    s2559 as *const () as usize,
    s2560 as *const () as usize,
    s2561 as *const () as usize,
    s2562 as *const () as usize,
    s2563 as *const () as usize,
    s2564 as *const () as usize,
    s2565 as *const () as usize,
    s2566 as *const () as usize,
    s2567 as *const () as usize,
    s2568 as *const () as usize,
    s2569 as *const () as usize,
    s2570 as *const () as usize,
    s2571 as *const () as usize,
    s2572 as *const () as usize,
    s2573 as *const () as usize,
    s2574 as *const () as usize,
    s2575 as *const () as usize,
    s2576 as *const () as usize,
    s2577 as *const () as usize,
    s2578 as *const () as usize,
    s2579 as *const () as usize,
    s2580 as *const () as usize,
    s2581 as *const () as usize,
    s2582 as *const () as usize,
    s2583 as *const () as usize,
    s2584 as *const () as usize,
    s2585 as *const () as usize,
    s2586 as *const () as usize,
    s2587 as *const () as usize,
    s2588 as *const () as usize,
    s2589 as *const () as usize,
    s2590 as *const () as usize,
    s2591 as *const () as usize,
    s2592 as *const () as usize,
    s2593 as *const () as usize,
    s2594 as *const () as usize,
    s2595 as *const () as usize,
    s2596 as *const () as usize,
    s2597 as *const () as usize,
    s2598 as *const () as usize,
    s2599 as *const () as usize,
    s2600 as *const () as usize,
    s2601 as *const () as usize,
    s2602 as *const () as usize,
    s2603 as *const () as usize,
    s2604 as *const () as usize,
    s2605 as *const () as usize,
    s2606 as *const () as usize,
    s2607 as *const () as usize,
    s2608 as *const () as usize,
    s2609 as *const () as usize,
    s2610 as *const () as usize,
    s2611 as *const () as usize,
    s2612 as *const () as usize,
    s2613 as *const () as usize,
    s2614 as *const () as usize,
    s2615 as *const () as usize,
    s2616 as *const () as usize,
    s2617 as *const () as usize,
    s2618 as *const () as usize,
    s2619 as *const () as usize,
    s2620 as *const () as usize,
    s2621 as *const () as usize,
    s2622 as *const () as usize,
    s2623 as *const () as usize,
    s2624 as *const () as usize,
    s2625 as *const () as usize,
    s2626 as *const () as usize,
    s2627 as *const () as usize,
    s2628 as *const () as usize,
    s2629 as *const () as usize,
    s2630 as *const () as usize,
    s2631 as *const () as usize,
    s2632 as *const () as usize,
    s2633 as *const () as usize,
    s2634 as *const () as usize,
    s2635 as *const () as usize,
    s2636 as *const () as usize,
    s2637 as *const () as usize,
    s2638 as *const () as usize,
    s2639 as *const () as usize,
    s2640 as *const () as usize,
    s2641 as *const () as usize,
    s2642 as *const () as usize,
    s2643 as *const () as usize,
    s2644 as *const () as usize,
    s2645 as *const () as usize,
    s2646 as *const () as usize,
    s2647 as *const () as usize,
    s2648 as *const () as usize,
    s2649 as *const () as usize,
    s2650 as *const () as usize,
    s2651 as *const () as usize,
    s2652 as *const () as usize,
    s2653 as *const () as usize,
    s2654 as *const () as usize,
    s2655 as *const () as usize,
    s2656 as *const () as usize,
    s2657 as *const () as usize,
    s2658 as *const () as usize,
    s2659 as *const () as usize,
    s2660 as *const () as usize,
    s2661 as *const () as usize,
    s2662 as *const () as usize,
    s2663 as *const () as usize,
    s2664 as *const () as usize,
    s2665 as *const () as usize,
    s2666 as *const () as usize,
    s2667 as *const () as usize,
    s2668 as *const () as usize,
    s2669 as *const () as usize,
    s2670 as *const () as usize,
    s2671 as *const () as usize,
    s2672 as *const () as usize,
    s2673 as *const () as usize,
    s2674 as *const () as usize,
    s2675 as *const () as usize,
    s2676 as *const () as usize,
    s2677 as *const () as usize,
    s2678 as *const () as usize,
    s2679 as *const () as usize,
    s2680 as *const () as usize,
    s2681 as *const () as usize,
    s2682 as *const () as usize,
    s2683 as *const () as usize,
    s2684 as *const () as usize,
    s2685 as *const () as usize,
    s2686 as *const () as usize,
    s2687 as *const () as usize,
    s2688 as *const () as usize,
    s2689 as *const () as usize,
    s2690 as *const () as usize,
    s2691 as *const () as usize,
    s2692 as *const () as usize,
    s2693 as *const () as usize,
    s2694 as *const () as usize,
    s2695 as *const () as usize,
    s2696 as *const () as usize,
    s2697 as *const () as usize,
    s2698 as *const () as usize,
    s2699 as *const () as usize,
    s2700 as *const () as usize,
    s2701 as *const () as usize,
    s2702 as *const () as usize,
    s2703 as *const () as usize,
    s2704 as *const () as usize,
    s2705 as *const () as usize,
    s2706 as *const () as usize,
    s2707 as *const () as usize,
    s2708 as *const () as usize,
    s2709 as *const () as usize,
    s2710 as *const () as usize,
    s2711 as *const () as usize,
    s2712 as *const () as usize,
    s2713 as *const () as usize,
    s2714 as *const () as usize,
    s2715 as *const () as usize,
    s2716 as *const () as usize,
    s2717 as *const () as usize,
    s2718 as *const () as usize,
    s2719 as *const () as usize,
    s2720 as *const () as usize,
    s2721 as *const () as usize,
    s2722 as *const () as usize,
    s2723 as *const () as usize,
    s2724 as *const () as usize,
    s2725 as *const () as usize,
    s2726 as *const () as usize,
    s2727 as *const () as usize,
    s2728 as *const () as usize,
    s2729 as *const () as usize,
    s2730 as *const () as usize,
    s2731 as *const () as usize,
    s2732 as *const () as usize,
    s2733 as *const () as usize,
    s2734 as *const () as usize,
    s2735 as *const () as usize,
    s2736 as *const () as usize,
    s2737 as *const () as usize,
    s2738 as *const () as usize,
    s2739 as *const () as usize,
    s2740 as *const () as usize,
    s2741 as *const () as usize,
    s2742 as *const () as usize,
    s2743 as *const () as usize,
    s2744 as *const () as usize,
    s2745 as *const () as usize,
    s2746 as *const () as usize,
    s2747 as *const () as usize,
    s2748 as *const () as usize,
    s2749 as *const () as usize,
    s2750 as *const () as usize,
    s2751 as *const () as usize,
    s2752 as *const () as usize,
    s2753 as *const () as usize,
    s2754 as *const () as usize,
    s2755 as *const () as usize,
    s2756 as *const () as usize,
    s2757 as *const () as usize,
    s2758 as *const () as usize,
    s2759 as *const () as usize,
    s2760 as *const () as usize,
    s2761 as *const () as usize,
    s2762 as *const () as usize,
    s2763 as *const () as usize,
    s2764 as *const () as usize,
    s2765 as *const () as usize,
    s2766 as *const () as usize,
    s2767 as *const () as usize,
    s2768 as *const () as usize,
    s2769 as *const () as usize,
    s2770 as *const () as usize,
    s2771 as *const () as usize,
    s2772 as *const () as usize,
    s2773 as *const () as usize,
    s2774 as *const () as usize,
    s2775 as *const () as usize,
    s2776 as *const () as usize,
    s2777 as *const () as usize,
    s2778 as *const () as usize,
    s2779 as *const () as usize,
    s2780 as *const () as usize,
    s2781 as *const () as usize,
    s2782 as *const () as usize,
    s2783 as *const () as usize,
    s2784 as *const () as usize,
    s2785 as *const () as usize,
    s2786 as *const () as usize,
    s2787 as *const () as usize,
    s2788 as *const () as usize,
    s2789 as *const () as usize,
    s2790 as *const () as usize,
    s2791 as *const () as usize,
    s2792 as *const () as usize,
    s2793 as *const () as usize,
    s2794 as *const () as usize,
    s2795 as *const () as usize,
    s2796 as *const () as usize,
    s2797 as *const () as usize,
    s2798 as *const () as usize,
    s2799 as *const () as usize,
    s2800 as *const () as usize,
    s2801 as *const () as usize,
    s2802 as *const () as usize,
    s2803 as *const () as usize,
    s2804 as *const () as usize,
    s2805 as *const () as usize,
    s2806 as *const () as usize,
    s2807 as *const () as usize,
    s2808 as *const () as usize,
    s2809 as *const () as usize,
    s2810 as *const () as usize,
    s2811 as *const () as usize,
    s2812 as *const () as usize,
    s2813 as *const () as usize,
    s2814 as *const () as usize,
    s2815 as *const () as usize,
    s2816 as *const () as usize,
    s2817 as *const () as usize,
    s2818 as *const () as usize,
    s2819 as *const () as usize,
    s2820 as *const () as usize,
    s2821 as *const () as usize,
    s2822 as *const () as usize,
    s2823 as *const () as usize,
    s2824 as *const () as usize,
    s2825 as *const () as usize,
    s2826 as *const () as usize,
    s2827 as *const () as usize,
    s2828 as *const () as usize,
    s2829 as *const () as usize,
    s2830 as *const () as usize,
    s2831 as *const () as usize,
    s2832 as *const () as usize,
    s2833 as *const () as usize,
    s2834 as *const () as usize,
    s2835 as *const () as usize,
    s2836 as *const () as usize,
    s2837 as *const () as usize,
    s2838 as *const () as usize,
    s2839 as *const () as usize,
    s2840 as *const () as usize,
    s2841 as *const () as usize,
    s2842 as *const () as usize,
    s2843 as *const () as usize,
    s2844 as *const () as usize,
    s2845 as *const () as usize,
    s2846 as *const () as usize,
    s2847 as *const () as usize,
    s2848 as *const () as usize,
    s2849 as *const () as usize,
    s2850 as *const () as usize,
    s2851 as *const () as usize,
    s2852 as *const () as usize,
    s2853 as *const () as usize,
    s2854 as *const () as usize,
    s2855 as *const () as usize,
    s2856 as *const () as usize,
    s2857 as *const () as usize,
    s2858 as *const () as usize,
    s2859 as *const () as usize,
    s2860 as *const () as usize,
    s2861 as *const () as usize,
    s2862 as *const () as usize,
    s2863 as *const () as usize,
    s2864 as *const () as usize,
    s2865 as *const () as usize,
    s2866 as *const () as usize,
    s2867 as *const () as usize,
    s2868 as *const () as usize,
    s2869 as *const () as usize,
    s2870 as *const () as usize,
    s2871 as *const () as usize,
    s2872 as *const () as usize,
    s2873 as *const () as usize,
    s2874 as *const () as usize,
    s2875 as *const () as usize,
    s2876 as *const () as usize,
    s2877 as *const () as usize,
    s2878 as *const () as usize,
    s2879 as *const () as usize,
    s2880 as *const () as usize,
    s2881 as *const () as usize,
    s2882 as *const () as usize,
    s2883 as *const () as usize,
    s2884 as *const () as usize,
    s2885 as *const () as usize,
    s2886 as *const () as usize,
    s2887 as *const () as usize,
    s2888 as *const () as usize,
    s2889 as *const () as usize,
    s2890 as *const () as usize,
    s2891 as *const () as usize,
    s2892 as *const () as usize,
    s2893 as *const () as usize,
    s2894 as *const () as usize,
    s2895 as *const () as usize,
    s2896 as *const () as usize,
    s2897 as *const () as usize,
    s2898 as *const () as usize,
    s2899 as *const () as usize,
    s2900 as *const () as usize,
    s2901 as *const () as usize,
    s2902 as *const () as usize,
    s2903 as *const () as usize,
    s2904 as *const () as usize,
    s2905 as *const () as usize,
    s2906 as *const () as usize,
    s2907 as *const () as usize,
    s2908 as *const () as usize,
    s2909 as *const () as usize,
    s2910 as *const () as usize,
    s2911 as *const () as usize,
    s2912 as *const () as usize,
    s2913 as *const () as usize,
    s2914 as *const () as usize,
    s2915 as *const () as usize,
    s2916 as *const () as usize,
    s2917 as *const () as usize,
    s2918 as *const () as usize,
    s2919 as *const () as usize,
    s2920 as *const () as usize,
    s2921 as *const () as usize,
    s2922 as *const () as usize,
    s2923 as *const () as usize,
    s2924 as *const () as usize,
    s2925 as *const () as usize,
    s2926 as *const () as usize,
    s2927 as *const () as usize,
    s2928 as *const () as usize,
    s2929 as *const () as usize,
    s2930 as *const () as usize,
    s2931 as *const () as usize,
    s2932 as *const () as usize,
    s2933 as *const () as usize,
    s2934 as *const () as usize,
    s2935 as *const () as usize,
    s2936 as *const () as usize,
    s2937 as *const () as usize,
    s2938 as *const () as usize,
    s2939 as *const () as usize,
    s2940 as *const () as usize,
    s2941 as *const () as usize,
    s2942 as *const () as usize,
    s2943 as *const () as usize,
    s2944 as *const () as usize,
    s2945 as *const () as usize,
    s2946 as *const () as usize,
    s2947 as *const () as usize,
    s2948 as *const () as usize,
    s2949 as *const () as usize,
    s2950 as *const () as usize,
    s2951 as *const () as usize,
    s2952 as *const () as usize,
    s2953 as *const () as usize,
    s2954 as *const () as usize,
    s2955 as *const () as usize,
    s2956 as *const () as usize,
    s2957 as *const () as usize,
    s2958 as *const () as usize,
    s2959 as *const () as usize,
    s2960 as *const () as usize,
    s2961 as *const () as usize,
    s2962 as *const () as usize,
    s2963 as *const () as usize,
    s2964 as *const () as usize,
    s2965 as *const () as usize,
    s2966 as *const () as usize,
    s2967 as *const () as usize,
    s2968 as *const () as usize,
    s2969 as *const () as usize,
    s2970 as *const () as usize,
    s2971 as *const () as usize,
    s2972 as *const () as usize,
    s2973 as *const () as usize,
    s2974 as *const () as usize,
    s2975 as *const () as usize,
    s2976 as *const () as usize,
    s2977 as *const () as usize,
    s2978 as *const () as usize,
    s2979 as *const () as usize,
    s2980 as *const () as usize,
    s2981 as *const () as usize,
    s2982 as *const () as usize,
    s2983 as *const () as usize,
    s2984 as *const () as usize,
    s2985 as *const () as usize,
    s2986 as *const () as usize,
    s2987 as *const () as usize,
    s2988 as *const () as usize,
    s2989 as *const () as usize,
    s2990 as *const () as usize,
    s2991 as *const () as usize,
    s2992 as *const () as usize,
    s2993 as *const () as usize,
    s2994 as *const () as usize,
    s2995 as *const () as usize,
    s2996 as *const () as usize,
    s2997 as *const () as usize,
    s2998 as *const () as usize,
    s2999 as *const () as usize,
    s3000 as *const () as usize,
    s3001 as *const () as usize,
    s3002 as *const () as usize,
    s3003 as *const () as usize,
    s3004 as *const () as usize,
    s3005 as *const () as usize,
    s3006 as *const () as usize,
    s3007 as *const () as usize,
    s3008 as *const () as usize,
    s3009 as *const () as usize,
    s3010 as *const () as usize,
    s3011 as *const () as usize,
    s3012 as *const () as usize,
    s3013 as *const () as usize,
    s3014 as *const () as usize,
    s3015 as *const () as usize,
    s3016 as *const () as usize,
    s3017 as *const () as usize,
    s3018 as *const () as usize,
    s3019 as *const () as usize,
    s3020 as *const () as usize,
    s3021 as *const () as usize,
    s3022 as *const () as usize,
    s3023 as *const () as usize,
    s3024 as *const () as usize,
    s3025 as *const () as usize,
    s3026 as *const () as usize,
    s3027 as *const () as usize,
    s3028 as *const () as usize,
    s3029 as *const () as usize,
    s3030 as *const () as usize,
    s3031 as *const () as usize,
    s3032 as *const () as usize,
    s3033 as *const () as usize,
    s3034 as *const () as usize,
    s3035 as *const () as usize,
    s3036 as *const () as usize,
    s3037 as *const () as usize,
    s3038 as *const () as usize,
    s3039 as *const () as usize,
    s3040 as *const () as usize,
    s3041 as *const () as usize,
    s3042 as *const () as usize,
    s3043 as *const () as usize,
    s3044 as *const () as usize,
    s3045 as *const () as usize,
    s3046 as *const () as usize,
    s3047 as *const () as usize,
    s3048 as *const () as usize,
    s3049 as *const () as usize,
    s3050 as *const () as usize,
    s3051 as *const () as usize,
    s3052 as *const () as usize,
    s3053 as *const () as usize,
    s3054 as *const () as usize,
    s3055 as *const () as usize,
    s3056 as *const () as usize,
    s3057 as *const () as usize,
    s3058 as *const () as usize,
    s3059 as *const () as usize,
    s3060 as *const () as usize,
    s3061 as *const () as usize,
    s3062 as *const () as usize,
    s3063 as *const () as usize,
    s3064 as *const () as usize,
    s3065 as *const () as usize,
    s3066 as *const () as usize,
    s3067 as *const () as usize,
    s3068 as *const () as usize,
    s3069 as *const () as usize,
    s3070 as *const () as usize,
    s3071 as *const () as usize,
    s3072 as *const () as usize,
    s3073 as *const () as usize,
    s3074 as *const () as usize,
    s3075 as *const () as usize,
    s3076 as *const () as usize,
    s3077 as *const () as usize,
    s3078 as *const () as usize,
    s3079 as *const () as usize,
    s3080 as *const () as usize,
    s3081 as *const () as usize,
    s3082 as *const () as usize,
    s3083 as *const () as usize,
    s3084 as *const () as usize,
    s3085 as *const () as usize,
    s3086 as *const () as usize,
    s3087 as *const () as usize,
    s3088 as *const () as usize,
    s3089 as *const () as usize,
    s3090 as *const () as usize,
    s3091 as *const () as usize,
    s3092 as *const () as usize,
    s3093 as *const () as usize,
    s3094 as *const () as usize,
    s3095 as *const () as usize,
    s3096 as *const () as usize,
    s3097 as *const () as usize,
    s3098 as *const () as usize,
    s3099 as *const () as usize,
    s3100 as *const () as usize,
    s3101 as *const () as usize,
    s3102 as *const () as usize,
    s3103 as *const () as usize,
    s3104 as *const () as usize,
    s3105 as *const () as usize,
    s3106 as *const () as usize,
    s3107 as *const () as usize,
    s3108 as *const () as usize,
    s3109 as *const () as usize,
    s3110 as *const () as usize,
    s3111 as *const () as usize,
    s3112 as *const () as usize,
    s3113 as *const () as usize,
    s3114 as *const () as usize,
    s3115 as *const () as usize,
    s3116 as *const () as usize,
    s3117 as *const () as usize,
    s3118 as *const () as usize,
    s3119 as *const () as usize,
    s3120 as *const () as usize,
    s3121 as *const () as usize,
    s3122 as *const () as usize,
    s3123 as *const () as usize,
    s3124 as *const () as usize,
    s3125 as *const () as usize,
    s3126 as *const () as usize,
    s3127 as *const () as usize,
    s3128 as *const () as usize,
    s3129 as *const () as usize,
    s3130 as *const () as usize,
    s3131 as *const () as usize,
    s3132 as *const () as usize,
    s3133 as *const () as usize,
    s3134 as *const () as usize,
    s3135 as *const () as usize,
    s3136 as *const () as usize,
    s3137 as *const () as usize,
    s3138 as *const () as usize,
    s3139 as *const () as usize,
    s3140 as *const () as usize,
    s3141 as *const () as usize,
    s3142 as *const () as usize,
    s3143 as *const () as usize,
    s3144 as *const () as usize,
    s3145 as *const () as usize,
    s3146 as *const () as usize,
    s3147 as *const () as usize,
    s3148 as *const () as usize,
    s3149 as *const () as usize,
    s3150 as *const () as usize,
    s3151 as *const () as usize,
    s3152 as *const () as usize,
] }
