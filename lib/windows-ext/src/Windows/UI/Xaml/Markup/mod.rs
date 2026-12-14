#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IComponentConnector(::windows_core::IUnknown);
impl IComponentConnector {}
::windows_core::imp::interface_hierarchy!(
    IComponentConnector, ::windows_core::IUnknown, ::windows_core::IInspectable
);
impl ::windows_core::RuntimeType for IComponentConnector {
    const SIGNATURE: ::windows_core::imp::ConstBuffer = ::windows_core::imp::ConstBuffer::from_slice(
        b"{f6790987-e6e5-47f2-92c6-eccce4ba159a}",
    );
}
unsafe impl ::windows_core::Interface for IComponentConnector {
    type Vtable = IComponentConnector_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IComponentConnector {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0xf6790987_e6e5_47f2_92c6_eccce4ba159a,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IComponentConnector_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
    pub Connect: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        connectionid: i32,
        target: *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IComponentConnector2(::windows_core::IUnknown);
impl IComponentConnector2 {}
::windows_core::imp::interface_hierarchy!(
    IComponentConnector2, ::windows_core::IUnknown, ::windows_core::IInspectable
);
impl ::windows_core::RuntimeType for IComponentConnector2 {
    const SIGNATURE: ::windows_core::imp::ConstBuffer = ::windows_core::imp::ConstBuffer::from_slice(
        b"{dc8f368b-eccc-498e-b139-91142254d7ae}",
    );
}
unsafe impl ::windows_core::Interface for IComponentConnector2 {
    type Vtable = IComponentConnector2_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IComponentConnector2 {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0xdc8f368b_eccc_498e_b139_91142254d7ae,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IComponentConnector2_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
    pub GetBindingConnector: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        connectionid: i32,
        target: *mut ::core::ffi::c_void,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IDataTemplateComponent(::windows_core::IUnknown);
impl IDataTemplateComponent {}
::windows_core::imp::interface_hierarchy!(
    IDataTemplateComponent, ::windows_core::IUnknown, ::windows_core::IInspectable
);
impl ::windows_core::RuntimeType for IDataTemplateComponent {
    const SIGNATURE: ::windows_core::imp::ConstBuffer = ::windows_core::imp::ConstBuffer::from_slice(
        b"{08429dc8-8ab0-4747-aa9a-feadfc8da8e1}",
    );
}
unsafe impl ::windows_core::Interface for IDataTemplateComponent {
    type Vtable = IDataTemplateComponent_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IDataTemplateComponent {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0x08429dc8_8ab0_4747_aa9a_feadfc8da8e1,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IDataTemplateComponent_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
    pub Recycle: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub ProcessBindings: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        item: *mut ::core::ffi::c_void,
        itemindex: i32,
        phase: i32,
        nextphase: *mut i32,
    ) -> ::windows_core::HRESULT,
}
#[doc(hidden)]
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IMarkupExtension(::windows_core::IUnknown);
unsafe impl ::windows_core::Interface for IMarkupExtension {
    type Vtable = IMarkupExtension_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IMarkupExtension {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0x1ee3416d_562b_486e_9ee5_0f0cbcc8048c,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IMarkupExtension_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
}
#[doc(hidden)]
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IMarkupExtensionFactory(::windows_core::IUnknown);
unsafe impl ::windows_core::Interface for IMarkupExtensionFactory {
    type Vtable = IMarkupExtensionFactory_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IMarkupExtensionFactory {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0x65329c05_fb5a_4567_9d55_5cdfbada2739,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IMarkupExtensionFactory_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        baseinterface: *mut ::core::ffi::c_void,
        innerinterface: *mut *mut ::core::ffi::c_void,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
}
#[doc(hidden)]
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IMarkupExtensionOverrides(::windows_core::IUnknown);
unsafe impl ::windows_core::Interface for IMarkupExtensionOverrides {
    type Vtable = IMarkupExtensionOverrides_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IMarkupExtensionOverrides {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0x393779bf_b9c0_4ffb_a57f_58e7356e425f,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IMarkupExtensionOverrides_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
    pub ProvideValue: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
}
#[doc(hidden)]
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IXamlBinaryWriter(::windows_core::IUnknown);
unsafe impl ::windows_core::Interface for IXamlBinaryWriter {
    type Vtable = IXamlBinaryWriter_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IXamlBinaryWriter {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0x829d2ad3_620a_46f6_845d_436a05927100,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IXamlBinaryWriter_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
}
#[doc(hidden)]
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IXamlBinaryWriterStatics(::windows_core::IUnknown);
unsafe impl ::windows_core::Interface for IXamlBinaryWriterStatics {
    type Vtable = IXamlBinaryWriterStatics_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IXamlBinaryWriterStatics {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0x0d8ed07a_9b82_4aa8_b68b_026f2de1cc86,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IXamlBinaryWriterStatics_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
    Write: usize,
}
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IXamlBindScopeDiagnostics(::windows_core::IUnknown);
impl IXamlBindScopeDiagnostics {}
::windows_core::imp::interface_hierarchy!(
    IXamlBindScopeDiagnostics, ::windows_core::IUnknown, ::windows_core::IInspectable
);
impl ::windows_core::RuntimeType for IXamlBindScopeDiagnostics {
    const SIGNATURE: ::windows_core::imp::ConstBuffer = ::windows_core::imp::ConstBuffer::from_slice(
        b"{f264a29d-bded-43aa-a5b0-26ac21a81eb8}",
    );
}
unsafe impl ::windows_core::Interface for IXamlBindScopeDiagnostics {
    type Vtable = IXamlBindScopeDiagnostics_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IXamlBindScopeDiagnostics {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0xf264a29d_bded_43aa_a5b0_26ac21a81eb8,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IXamlBindScopeDiagnostics_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
    pub Disable: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        linenumber: i32,
        columnnumber: i32,
    ) -> ::windows_core::HRESULT,
}
#[doc(hidden)]
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IXamlBindingHelper(::windows_core::IUnknown);
unsafe impl ::windows_core::Interface for IXamlBindingHelper {
    type Vtable = IXamlBindingHelper_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IXamlBindingHelper {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0xfaa6fb06_8ab9_4ef7_8ae7_fbd30bbfd06d,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IXamlBindingHelper_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
}
#[doc(hidden)]
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IXamlBindingHelperStatics(::windows_core::IUnknown);
unsafe impl ::windows_core::Interface for IXamlBindingHelperStatics {
    type Vtable = IXamlBindingHelperStatics_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IXamlBindingHelperStatics {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0xf65cfb71_c80c_4ffa_86ee_558754ee336d,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IXamlBindingHelperStatics_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
    pub DataTemplateComponentProperty: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub GetDataTemplateComponent: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        element: *mut ::core::ffi::c_void,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub SetDataTemplateComponent: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        element: *mut ::core::ffi::c_void,
        value: *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub SuspendRendering: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        target: *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub ResumeRendering: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        target: *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub ConvertValue: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        r#type: ::std::mem::MaybeUninit<super::Interop::TypeName>,
        value: *mut ::core::ffi::c_void,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromString: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: ::std::mem::MaybeUninit<::windows_core::HSTRING>,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromBoolean: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: bool,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromChar16: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: u16,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromDateTime: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: super::super::super::Foundation::DateTime,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromDouble: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: f64,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromInt32: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: i32,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromUInt32: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: u32,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromInt64: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: i64,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromUInt64: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: u64,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromSingle: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: f32,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromPoint: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: super::super::super::Foundation::Point,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromRect: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: super::super::super::Foundation::Rect,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromSize: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: super::super::super::Foundation::Size,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromTimeSpan: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: super::super::super::Foundation::TimeSpan,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromByte: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: u8,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromUri: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub SetPropertyFromObject: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        dependencyobject: *mut ::core::ffi::c_void,
        propertytoset: *mut ::core::ffi::c_void,
        value: *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
}
#[doc(hidden)]
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IXamlMarkupHelper(::windows_core::IUnknown);
unsafe impl ::windows_core::Interface for IXamlMarkupHelper {
    type Vtable = IXamlMarkupHelper_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IXamlMarkupHelper {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0xd0e6673c_5342_44ef_85a7_ed327a739d9a,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IXamlMarkupHelper_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
}
#[doc(hidden)]
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IXamlMarkupHelperStatics(::windows_core::IUnknown);
unsafe impl ::windows_core::Interface for IXamlMarkupHelperStatics {
    type Vtable = IXamlMarkupHelperStatics_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IXamlMarkupHelperStatics {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0xc9bc3725_f34f_445c_81a2_6b72a5e8f072,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IXamlMarkupHelperStatics_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
    pub UnloadObject: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        element: *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IXamlMember(::windows_core::IUnknown);
impl IXamlMember {}
::windows_core::imp::interface_hierarchy!(
    IXamlMember, ::windows_core::IUnknown, ::windows_core::IInspectable
);
impl ::windows_core::RuntimeType for IXamlMember {
    const SIGNATURE: ::windows_core::imp::ConstBuffer = ::windows_core::imp::ConstBuffer::from_slice(
        b"{c541f58c-43a9-4216-b718-e0b11b14e93e}",
    );
}
unsafe impl ::windows_core::Interface for IXamlMember {
    type Vtable = IXamlMember_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IXamlMember {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0xc541f58c_43a9_4216_b718_e0b11b14e93e,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IXamlMember_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
    pub IsAttachable: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut bool,
    ) -> ::windows_core::HRESULT,
    pub IsDependencyProperty: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut bool,
    ) -> ::windows_core::HRESULT,
    pub IsReadOnly: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut bool,
    ) -> ::windows_core::HRESULT,
    pub Name: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut ::std::mem::MaybeUninit<::windows_core::HSTRING>,
    ) -> ::windows_core::HRESULT,
    pub TargetType: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub Type: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub GetValue: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        instance: *mut ::core::ffi::c_void,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub SetValue: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        instance: *mut ::core::ffi::c_void,
        value: *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IXamlMetadataProvider(::windows_core::IUnknown);
impl IXamlMetadataProvider {}
::windows_core::imp::interface_hierarchy!(
    IXamlMetadataProvider, ::windows_core::IUnknown, ::windows_core::IInspectable
);
impl ::windows_core::RuntimeType for IXamlMetadataProvider {
    const SIGNATURE: ::windows_core::imp::ConstBuffer = ::windows_core::imp::ConstBuffer::from_slice(
        b"{b3765d69-68a5-4b32-8861-fdb90c1f5836}",
    );
}
unsafe impl ::windows_core::Interface for IXamlMetadataProvider {
    type Vtable = IXamlMetadataProvider_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IXamlMetadataProvider {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0xb3765d69_68a5_4b32_8861_fdb90c1f5836,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IXamlMetadataProvider_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
    pub GetXamlType: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        r#type: ::std::mem::MaybeUninit<super::Interop::TypeName>,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub GetXamlTypeByFullName: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        fullname: ::std::mem::MaybeUninit<::windows_core::HSTRING>,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub GetXmlnsDefinitions: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result_size__: *mut u32,
        result__: *mut *mut ::std::mem::MaybeUninit<XmlnsDefinition>,
    ) -> ::windows_core::HRESULT,
}
#[doc(hidden)]
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IXamlReader(::windows_core::IUnknown);
unsafe impl ::windows_core::Interface for IXamlReader {
    type Vtable = IXamlReader_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IXamlReader {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0x24374cf1_cceb_48bf_a514_41b0186f84c2,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IXamlReader_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
}
#[doc(hidden)]
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IXamlReaderStatics(::windows_core::IUnknown);
unsafe impl ::windows_core::Interface for IXamlReaderStatics {
    type Vtable = IXamlReaderStatics_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IXamlReaderStatics {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0x9891c6bd_534f_4955_b85a_8a8dc0dca602,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IXamlReaderStatics_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
    pub Load: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        xaml: ::std::mem::MaybeUninit<::windows_core::HSTRING>,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub LoadWithInitialTemplateValidation: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        xaml: ::std::mem::MaybeUninit<::windows_core::HSTRING>,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IXamlType(::windows_core::IUnknown);
impl IXamlType {}
::windows_core::imp::interface_hierarchy!(
    IXamlType, ::windows_core::IUnknown, ::windows_core::IInspectable
);
impl ::windows_core::RuntimeType for IXamlType {
    const SIGNATURE: ::windows_core::imp::ConstBuffer = ::windows_core::imp::ConstBuffer::from_slice(
        b"{7920eab1-a2e5-479a-bd50-6cef3c0b4970}",
    );
}
unsafe impl ::windows_core::Interface for IXamlType {
    type Vtable = IXamlType_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IXamlType {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0x7920eab1_a2e5_479a_bd50_6cef3c0b4970,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IXamlType_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
    pub BaseType: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub ContentProperty: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub FullName: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut ::std::mem::MaybeUninit<::windows_core::HSTRING>,
    ) -> ::windows_core::HRESULT,
    pub IsArray: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut bool,
    ) -> ::windows_core::HRESULT,
    pub IsCollection: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut bool,
    ) -> ::windows_core::HRESULT,
    pub IsConstructible: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut bool,
    ) -> ::windows_core::HRESULT,
    pub IsDictionary: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut bool,
    ) -> ::windows_core::HRESULT,
    pub IsMarkupExtension: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut bool,
    ) -> ::windows_core::HRESULT,
    pub IsBindable: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut bool,
    ) -> ::windows_core::HRESULT,
    pub ItemType: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub KeyType: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub UnderlyingType: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut ::std::mem::MaybeUninit<super::Interop::TypeName>,
    ) -> ::windows_core::HRESULT,
    pub ActivateInstance: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub CreateFromString: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        value: ::std::mem::MaybeUninit<::windows_core::HSTRING>,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub GetMember: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        name: ::std::mem::MaybeUninit<::windows_core::HSTRING>,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub AddToVector: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        instance: *mut ::core::ffi::c_void,
        value: *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub AddToMap: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        instance: *mut ::core::ffi::c_void,
        key: *mut ::core::ffi::c_void,
        value: *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
    pub RunInitializer: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct IXamlType2(::windows_core::IUnknown);
impl IXamlType2 {}
::windows_core::imp::interface_hierarchy!(
    IXamlType2, ::windows_core::IUnknown, ::windows_core::IInspectable
);
impl ::windows_core::CanTryInto<IXamlType> for IXamlType2 {}
impl ::windows_core::RuntimeType for IXamlType2 {
    const SIGNATURE: ::windows_core::imp::ConstBuffer = ::windows_core::imp::ConstBuffer::from_slice(
        b"{9f0c6e3b-433b-56ad-8f69-78a4dd3e64f9}",
    );
}
unsafe impl ::windows_core::Interface for IXamlType2 {
    type Vtable = IXamlType2_Vtbl;
}
unsafe impl ::windows_core::ComInterface for IXamlType2 {
    const IID: ::windows_core::GUID = ::windows_core::GUID::from_u128(
        0x9f0c6e3b_433b_56ad_8f69_78a4dd3e64f9,
    );
}
#[repr(C)]
#[doc(hidden)]
pub struct IXamlType2_Vtbl {
    pub base__: ::windows_core::IInspectable_Vtbl,
    pub BoxedType: unsafe extern "system" fn(
        this: *mut ::core::ffi::c_void,
        result__: *mut *mut ::core::ffi::c_void,
    ) -> ::windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct MarkupExtension(::windows_core::IUnknown);
impl MarkupExtension {}
impl ::windows_core::RuntimeType for MarkupExtension {
    const SIGNATURE: ::windows_core::imp::ConstBuffer = ::windows_core::imp::ConstBuffer::from_slice(
        b"rc(Windows.UI.Xaml.Markup.MarkupExtension;{1ee3416d-562b-486e-9ee5-0f0cbcc8048c})",
    );
}
unsafe impl ::windows_core::Interface for MarkupExtension {
    type Vtable = IMarkupExtension_Vtbl;
}
unsafe impl ::windows_core::ComInterface for MarkupExtension {
    const IID: ::windows_core::GUID = <IMarkupExtension as ::windows_core::ComInterface>::IID;
}
impl ::windows_core::RuntimeName for MarkupExtension {
    const NAME: &'static str = "Windows.UI.Xaml.Markup.MarkupExtension";
}
::windows_core::imp::interface_hierarchy!(
    MarkupExtension, ::windows_core::IUnknown, ::windows_core::IInspectable
);
unsafe impl ::core::marker::Send for MarkupExtension {}
unsafe impl ::core::marker::Sync for MarkupExtension {}
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct XamlBinaryWriter(::windows_core::IUnknown);
impl XamlBinaryWriter {}
impl ::windows_core::RuntimeType for XamlBinaryWriter {
    const SIGNATURE: ::windows_core::imp::ConstBuffer = ::windows_core::imp::ConstBuffer::from_slice(
        b"rc(Windows.UI.Xaml.Markup.XamlBinaryWriter;{829d2ad3-620a-46f6-845d-436a05927100})",
    );
}
unsafe impl ::windows_core::Interface for XamlBinaryWriter {
    type Vtable = IXamlBinaryWriter_Vtbl;
}
unsafe impl ::windows_core::ComInterface for XamlBinaryWriter {
    const IID: ::windows_core::GUID = <IXamlBinaryWriter as ::windows_core::ComInterface>::IID;
}
impl ::windows_core::RuntimeName for XamlBinaryWriter {
    const NAME: &'static str = "Windows.UI.Xaml.Markup.XamlBinaryWriter";
}
::windows_core::imp::interface_hierarchy!(
    XamlBinaryWriter, ::windows_core::IUnknown, ::windows_core::IInspectable
);
unsafe impl ::core::marker::Send for XamlBinaryWriter {}
unsafe impl ::core::marker::Sync for XamlBinaryWriter {}
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct XamlBindingHelper(::windows_core::IUnknown);
impl XamlBindingHelper {}
impl ::windows_core::RuntimeType for XamlBindingHelper {
    const SIGNATURE: ::windows_core::imp::ConstBuffer = ::windows_core::imp::ConstBuffer::from_slice(
        b"rc(Windows.UI.Xaml.Markup.XamlBindingHelper;{faa6fb06-8ab9-4ef7-8ae7-fbd30bbfd06d})",
    );
}
unsafe impl ::windows_core::Interface for XamlBindingHelper {
    type Vtable = IXamlBindingHelper_Vtbl;
}
unsafe impl ::windows_core::ComInterface for XamlBindingHelper {
    const IID: ::windows_core::GUID = <IXamlBindingHelper as ::windows_core::ComInterface>::IID;
}
impl ::windows_core::RuntimeName for XamlBindingHelper {
    const NAME: &'static str = "Windows.UI.Xaml.Markup.XamlBindingHelper";
}
::windows_core::imp::interface_hierarchy!(
    XamlBindingHelper, ::windows_core::IUnknown, ::windows_core::IInspectable
);
unsafe impl ::core::marker::Send for XamlBindingHelper {}
unsafe impl ::core::marker::Sync for XamlBindingHelper {}
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct XamlMarkupHelper(::windows_core::IUnknown);
impl XamlMarkupHelper {}
impl ::windows_core::RuntimeType for XamlMarkupHelper {
    const SIGNATURE: ::windows_core::imp::ConstBuffer = ::windows_core::imp::ConstBuffer::from_slice(
        b"rc(Windows.UI.Xaml.Markup.XamlMarkupHelper;{d0e6673c-5342-44ef-85a7-ed327a739d9a})",
    );
}
unsafe impl ::windows_core::Interface for XamlMarkupHelper {
    type Vtable = IXamlMarkupHelper_Vtbl;
}
unsafe impl ::windows_core::ComInterface for XamlMarkupHelper {
    const IID: ::windows_core::GUID = <IXamlMarkupHelper as ::windows_core::ComInterface>::IID;
}
impl ::windows_core::RuntimeName for XamlMarkupHelper {
    const NAME: &'static str = "Windows.UI.Xaml.Markup.XamlMarkupHelper";
}
::windows_core::imp::interface_hierarchy!(
    XamlMarkupHelper, ::windows_core::IUnknown, ::windows_core::IInspectable
);
unsafe impl ::core::marker::Send for XamlMarkupHelper {}
unsafe impl ::core::marker::Sync for XamlMarkupHelper {}
#[repr(transparent)]
#[derive(
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
    ::core::fmt::Debug,
    ::core::clone::Clone
)]
pub struct XamlReader(::windows_core::IUnknown);
impl XamlReader {
    pub fn Load(
        xaml: &::windows_core::HSTRING,
    ) -> ::windows_core::Result<::windows_core::IInspectable> {
        Self::IXamlReaderStatics(|this| unsafe {
            let mut result__ = ::std::mem::zeroed();
            (::windows_core::Interface::vtable(this)
                .Load)(
                    ::windows_core::Interface::as_raw(this),
                    ::core::mem::transmute_copy(xaml),
                    &mut result__,
                )
                .from_abi(result__)
        })
    }
    #[doc(hidden)]
    pub fn IXamlReaderStatics<
        R,
        F: FnOnce(&IXamlReaderStatics) -> ::windows_core::Result<R>,
    >(callback: F) -> ::windows_core::Result<R> {
        static SHARED: ::windows_core::imp::FactoryCache<
            XamlReader,
            IXamlReaderStatics,
        > = ::windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl ::windows_core::RuntimeType for XamlReader {
    const SIGNATURE: ::windows_core::imp::ConstBuffer = ::windows_core::imp::ConstBuffer::from_slice(
        b"rc(Windows.UI.Xaml.Markup.XamlReader;{24374cf1-cceb-48bf-a514-41b0186f84c2})",
    );
}
unsafe impl ::windows_core::Interface for XamlReader {
    type Vtable = IXamlReader_Vtbl;
}
unsafe impl ::windows_core::ComInterface for XamlReader {
    const IID: ::windows_core::GUID = <IXamlReader as ::windows_core::ComInterface>::IID;
}
impl ::windows_core::RuntimeName for XamlReader {
    const NAME: &'static str = "Windows.UI.Xaml.Markup.XamlReader";
}
::windows_core::imp::interface_hierarchy!(
    XamlReader, ::windows_core::IUnknown, ::windows_core::IInspectable
);
unsafe impl ::core::marker::Send for XamlReader {}
unsafe impl ::core::marker::Sync for XamlReader {}
#[repr(C)]
pub struct XamlBinaryWriterErrorInformation {
    pub InputStreamIndex: u32,
    pub LineNumber: u32,
    pub LinePosition: u32,
}
impl ::core::marker::Copy for XamlBinaryWriterErrorInformation {}
impl ::core::clone::Clone for XamlBinaryWriterErrorInformation {
    fn clone(&self) -> Self {
        *self
    }
}
impl ::core::fmt::Debug for XamlBinaryWriterErrorInformation {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_struct("XamlBinaryWriterErrorInformation")
            .field("InputStreamIndex", &self.InputStreamIndex)
            .field("LineNumber", &self.LineNumber)
            .field("LinePosition", &self.LinePosition)
            .finish()
    }
}
impl ::windows_core::TypeKind for XamlBinaryWriterErrorInformation {
    type TypeKind = ::windows_core::CopyType;
}
impl ::windows_core::RuntimeType for XamlBinaryWriterErrorInformation {
    const SIGNATURE: ::windows_core::imp::ConstBuffer = ::windows_core::imp::ConstBuffer::from_slice(
        b"struct(Windows.UI.Xaml.Markup.XamlBinaryWriterErrorInformation;u4;u4;u4)",
    );
}
impl ::core::cmp::PartialEq for XamlBinaryWriterErrorInformation {
    fn eq(&self, other: &Self) -> bool {
        self.InputStreamIndex == other.InputStreamIndex
            && self.LineNumber == other.LineNumber
            && self.LinePosition == other.LinePosition
    }
}
impl ::core::cmp::Eq for XamlBinaryWriterErrorInformation {}
impl ::core::default::Default for XamlBinaryWriterErrorInformation {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
#[repr(C)]
pub struct XmlnsDefinition {
    pub XmlNamespace: ::windows_core::HSTRING,
    pub Namespace: ::windows_core::HSTRING,
}
impl ::core::clone::Clone for XmlnsDefinition {
    fn clone(&self) -> Self {
        Self {
            XmlNamespace: self.XmlNamespace.clone(),
            Namespace: self.Namespace.clone(),
        }
    }
}
impl ::core::fmt::Debug for XmlnsDefinition {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_struct("XmlnsDefinition")
            .field("XmlNamespace", &self.XmlNamespace)
            .field("Namespace", &self.Namespace)
            .finish()
    }
}
impl ::windows_core::TypeKind for XmlnsDefinition {
    type TypeKind = ::windows_core::ValueType;
}
impl ::windows_core::RuntimeType for XmlnsDefinition {
    const SIGNATURE: ::windows_core::imp::ConstBuffer = ::windows_core::imp::ConstBuffer::from_slice(
        b"struct(Windows.UI.Xaml.Markup.XmlnsDefinition;string;string)",
    );
}
impl ::core::cmp::PartialEq for XmlnsDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.XmlNamespace == other.XmlNamespace && self.Namespace == other.Namespace
    }
}
impl ::core::cmp::Eq for XmlnsDefinition {}
impl ::core::default::Default for XmlnsDefinition {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
