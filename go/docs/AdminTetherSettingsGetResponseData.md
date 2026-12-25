# AdminTetherSettingsGetResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**RequireDeviceApproval** | Pointer to **bool** |  | [optional] 
**RetentionDays** | Pointer to **NullableInt32** | The organization&#39;s own period. null: as long as the plan keeps records. | [optional] 
**EffectiveRetentionDays** | Pointer to **NullableInt32** | The period in force: the shorter of the own period and the plan&#39;s. null: no limit. | [optional] 
**Mode** | Pointer to **string** | What devices are served now. enforce: Deny and Ask rules block or hold actions. record: rules only record what they would have done. | [optional] 
**ModeReason** | Pointer to **NullableString** | Why the mode is record. plan: the plan has no rules that deny. seats: fewer device seats than enrolled devices, or none. trial: an administrator keeps all rules in monitor mode. null with enforce. | [optional] 
**DeviceSeats** | Pointer to **int32** | Lumo Tether device seats that the organization holds. Rules deny while every enrolled device has a seat. | [optional] 
**Devices** | Pointer to **int32** | Devices that hold a place now: active devices, and waiting ones while approval is required. | [optional] 
**DeviceAllowance** | Pointer to **NullableInt32** | How many devices the organization may have. The larger of free_devices and device_seats; exactly device_seats while the mode is enforce for the plan. null: no limit. | [optional] 
**FreeDevices** | Pointer to **int32** | Devices that every plan records at no charge. | [optional] 

## Methods

### NewAdminTetherSettingsGetResponseData

`func NewAdminTetherSettingsGetResponseData() *AdminTetherSettingsGetResponseData`

NewAdminTetherSettingsGetResponseData instantiates a new AdminTetherSettingsGetResponseData object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminTetherSettingsGetResponseDataWithDefaults

`func NewAdminTetherSettingsGetResponseDataWithDefaults() *AdminTetherSettingsGetResponseData`

NewAdminTetherSettingsGetResponseDataWithDefaults instantiates a new AdminTetherSettingsGetResponseData object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetRequireDeviceApproval

`func (o *AdminTetherSettingsGetResponseData) GetRequireDeviceApproval() bool`

GetRequireDeviceApproval returns the RequireDeviceApproval field if non-nil, zero value otherwise.

### GetRequireDeviceApprovalOk

`func (o *AdminTetherSettingsGetResponseData) GetRequireDeviceApprovalOk() (*bool, bool)`

GetRequireDeviceApprovalOk returns a tuple with the RequireDeviceApproval field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRequireDeviceApproval

`func (o *AdminTetherSettingsGetResponseData) SetRequireDeviceApproval(v bool)`

SetRequireDeviceApproval sets RequireDeviceApproval field to given value.

### HasRequireDeviceApproval

`func (o *AdminTetherSettingsGetResponseData) HasRequireDeviceApproval() bool`

HasRequireDeviceApproval returns a boolean if a field has been set.

### GetRetentionDays

`func (o *AdminTetherSettingsGetResponseData) GetRetentionDays() int32`

GetRetentionDays returns the RetentionDays field if non-nil, zero value otherwise.

### GetRetentionDaysOk

`func (o *AdminTetherSettingsGetResponseData) GetRetentionDaysOk() (*int32, bool)`

GetRetentionDaysOk returns a tuple with the RetentionDays field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRetentionDays

`func (o *AdminTetherSettingsGetResponseData) SetRetentionDays(v int32)`

SetRetentionDays sets RetentionDays field to given value.

### HasRetentionDays

`func (o *AdminTetherSettingsGetResponseData) HasRetentionDays() bool`

HasRetentionDays returns a boolean if a field has been set.

### SetRetentionDaysNil

`func (o *AdminTetherSettingsGetResponseData) SetRetentionDaysNil(b bool)`

 SetRetentionDaysNil sets the value for RetentionDays to be an explicit nil

### UnsetRetentionDays
`func (o *AdminTetherSettingsGetResponseData) UnsetRetentionDays()`

UnsetRetentionDays ensures that no value is present for RetentionDays, not even an explicit nil
### GetEffectiveRetentionDays

`func (o *AdminTetherSettingsGetResponseData) GetEffectiveRetentionDays() int32`

GetEffectiveRetentionDays returns the EffectiveRetentionDays field if non-nil, zero value otherwise.

### GetEffectiveRetentionDaysOk

`func (o *AdminTetherSettingsGetResponseData) GetEffectiveRetentionDaysOk() (*int32, bool)`

GetEffectiveRetentionDaysOk returns a tuple with the EffectiveRetentionDays field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEffectiveRetentionDays

`func (o *AdminTetherSettingsGetResponseData) SetEffectiveRetentionDays(v int32)`

SetEffectiveRetentionDays sets EffectiveRetentionDays field to given value.

### HasEffectiveRetentionDays

`func (o *AdminTetherSettingsGetResponseData) HasEffectiveRetentionDays() bool`

HasEffectiveRetentionDays returns a boolean if a field has been set.

### SetEffectiveRetentionDaysNil

`func (o *AdminTetherSettingsGetResponseData) SetEffectiveRetentionDaysNil(b bool)`

 SetEffectiveRetentionDaysNil sets the value for EffectiveRetentionDays to be an explicit nil

### UnsetEffectiveRetentionDays
`func (o *AdminTetherSettingsGetResponseData) UnsetEffectiveRetentionDays()`

UnsetEffectiveRetentionDays ensures that no value is present for EffectiveRetentionDays, not even an explicit nil
### GetMode

`func (o *AdminTetherSettingsGetResponseData) GetMode() string`

GetMode returns the Mode field if non-nil, zero value otherwise.

### GetModeOk

`func (o *AdminTetherSettingsGetResponseData) GetModeOk() (*string, bool)`

GetModeOk returns a tuple with the Mode field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMode

`func (o *AdminTetherSettingsGetResponseData) SetMode(v string)`

SetMode sets Mode field to given value.

### HasMode

`func (o *AdminTetherSettingsGetResponseData) HasMode() bool`

HasMode returns a boolean if a field has been set.

### GetModeReason

`func (o *AdminTetherSettingsGetResponseData) GetModeReason() string`

GetModeReason returns the ModeReason field if non-nil, zero value otherwise.

### GetModeReasonOk

`func (o *AdminTetherSettingsGetResponseData) GetModeReasonOk() (*string, bool)`

GetModeReasonOk returns a tuple with the ModeReason field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetModeReason

`func (o *AdminTetherSettingsGetResponseData) SetModeReason(v string)`

SetModeReason sets ModeReason field to given value.

### HasModeReason

`func (o *AdminTetherSettingsGetResponseData) HasModeReason() bool`

HasModeReason returns a boolean if a field has been set.

### SetModeReasonNil

`func (o *AdminTetherSettingsGetResponseData) SetModeReasonNil(b bool)`

 SetModeReasonNil sets the value for ModeReason to be an explicit nil

### UnsetModeReason
`func (o *AdminTetherSettingsGetResponseData) UnsetModeReason()`

UnsetModeReason ensures that no value is present for ModeReason, not even an explicit nil
### GetDeviceSeats

`func (o *AdminTetherSettingsGetResponseData) GetDeviceSeats() int32`

GetDeviceSeats returns the DeviceSeats field if non-nil, zero value otherwise.

### GetDeviceSeatsOk

`func (o *AdminTetherSettingsGetResponseData) GetDeviceSeatsOk() (*int32, bool)`

GetDeviceSeatsOk returns a tuple with the DeviceSeats field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDeviceSeats

`func (o *AdminTetherSettingsGetResponseData) SetDeviceSeats(v int32)`

SetDeviceSeats sets DeviceSeats field to given value.

### HasDeviceSeats

`func (o *AdminTetherSettingsGetResponseData) HasDeviceSeats() bool`

HasDeviceSeats returns a boolean if a field has been set.

### GetDevices

`func (o *AdminTetherSettingsGetResponseData) GetDevices() int32`

GetDevices returns the Devices field if non-nil, zero value otherwise.

### GetDevicesOk

`func (o *AdminTetherSettingsGetResponseData) GetDevicesOk() (*int32, bool)`

GetDevicesOk returns a tuple with the Devices field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDevices

`func (o *AdminTetherSettingsGetResponseData) SetDevices(v int32)`

SetDevices sets Devices field to given value.

### HasDevices

`func (o *AdminTetherSettingsGetResponseData) HasDevices() bool`

HasDevices returns a boolean if a field has been set.

### GetDeviceAllowance

`func (o *AdminTetherSettingsGetResponseData) GetDeviceAllowance() int32`

GetDeviceAllowance returns the DeviceAllowance field if non-nil, zero value otherwise.

### GetDeviceAllowanceOk

`func (o *AdminTetherSettingsGetResponseData) GetDeviceAllowanceOk() (*int32, bool)`

GetDeviceAllowanceOk returns a tuple with the DeviceAllowance field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDeviceAllowance

`func (o *AdminTetherSettingsGetResponseData) SetDeviceAllowance(v int32)`

SetDeviceAllowance sets DeviceAllowance field to given value.

### HasDeviceAllowance

`func (o *AdminTetherSettingsGetResponseData) HasDeviceAllowance() bool`

HasDeviceAllowance returns a boolean if a field has been set.

### SetDeviceAllowanceNil

`func (o *AdminTetherSettingsGetResponseData) SetDeviceAllowanceNil(b bool)`

 SetDeviceAllowanceNil sets the value for DeviceAllowance to be an explicit nil

### UnsetDeviceAllowance
`func (o *AdminTetherSettingsGetResponseData) UnsetDeviceAllowance()`

UnsetDeviceAllowance ensures that no value is present for DeviceAllowance, not even an explicit nil
### GetFreeDevices

`func (o *AdminTetherSettingsGetResponseData) GetFreeDevices() int32`

GetFreeDevices returns the FreeDevices field if non-nil, zero value otherwise.

### GetFreeDevicesOk

`func (o *AdminTetherSettingsGetResponseData) GetFreeDevicesOk() (*int32, bool)`

GetFreeDevicesOk returns a tuple with the FreeDevices field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFreeDevices

`func (o *AdminTetherSettingsGetResponseData) SetFreeDevices(v int32)`

SetFreeDevices sets FreeDevices field to given value.

### HasFreeDevices

`func (o *AdminTetherSettingsGetResponseData) HasFreeDevices() bool`

HasFreeDevices returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


