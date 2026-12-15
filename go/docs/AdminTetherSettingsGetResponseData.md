# AdminTetherSettingsGetResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**RequireDeviceApproval** | Pointer to **bool** |  | [optional] 
**RetentionDays** | Pointer to **NullableInt32** | The organization&#39;s own period. null: as long as the plan keeps records. | [optional] 
**EffectiveRetentionDays** | Pointer to **NullableInt32** | The period in force: the shorter of the own period and the plan&#39;s. null: no limit. | [optional] 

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

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


