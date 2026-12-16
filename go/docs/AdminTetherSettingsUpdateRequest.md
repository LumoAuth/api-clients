# AdminTetherSettingsUpdateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**RequireDeviceApproval** | Pointer to **bool** |  | [optional] 
**RetentionDays** | Pointer to **NullableInt32** |  | [optional] 

## Methods

### NewAdminTetherSettingsUpdateRequest

`func NewAdminTetherSettingsUpdateRequest() *AdminTetherSettingsUpdateRequest`

NewAdminTetherSettingsUpdateRequest instantiates a new AdminTetherSettingsUpdateRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminTetherSettingsUpdateRequestWithDefaults

`func NewAdminTetherSettingsUpdateRequestWithDefaults() *AdminTetherSettingsUpdateRequest`

NewAdminTetherSettingsUpdateRequestWithDefaults instantiates a new AdminTetherSettingsUpdateRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetRequireDeviceApproval

`func (o *AdminTetherSettingsUpdateRequest) GetRequireDeviceApproval() bool`

GetRequireDeviceApproval returns the RequireDeviceApproval field if non-nil, zero value otherwise.

### GetRequireDeviceApprovalOk

`func (o *AdminTetherSettingsUpdateRequest) GetRequireDeviceApprovalOk() (*bool, bool)`

GetRequireDeviceApprovalOk returns a tuple with the RequireDeviceApproval field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRequireDeviceApproval

`func (o *AdminTetherSettingsUpdateRequest) SetRequireDeviceApproval(v bool)`

SetRequireDeviceApproval sets RequireDeviceApproval field to given value.

### HasRequireDeviceApproval

`func (o *AdminTetherSettingsUpdateRequest) HasRequireDeviceApproval() bool`

HasRequireDeviceApproval returns a boolean if a field has been set.

### GetRetentionDays

`func (o *AdminTetherSettingsUpdateRequest) GetRetentionDays() int32`

GetRetentionDays returns the RetentionDays field if non-nil, zero value otherwise.

### GetRetentionDaysOk

`func (o *AdminTetherSettingsUpdateRequest) GetRetentionDaysOk() (*int32, bool)`

GetRetentionDaysOk returns a tuple with the RetentionDays field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRetentionDays

`func (o *AdminTetherSettingsUpdateRequest) SetRetentionDays(v int32)`

SetRetentionDays sets RetentionDays field to given value.

### HasRetentionDays

`func (o *AdminTetherSettingsUpdateRequest) HasRetentionDays() bool`

HasRetentionDays returns a boolean if a field has been set.

### SetRetentionDaysNil

`func (o *AdminTetherSettingsUpdateRequest) SetRetentionDaysNil(b bool)`

 SetRetentionDaysNil sets the value for RetentionDays to be an explicit nil

### UnsetRetentionDays
`func (o *AdminTetherSettingsUpdateRequest) UnsetRetentionDays()`

UnsetRetentionDays ensures that no value is present for RetentionDays, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


