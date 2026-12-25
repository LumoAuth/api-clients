# AdminAgentStopsRulesResponseDataItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Name** | Pointer to **string** |  | [optional] 
**Label** | Pointer to **string** |  | [optional] 
**Description** | Pointer to **string** |  | [optional] 
**Enabled** | Pointer to **bool** |  | [optional] 
**Threshold** | Pointer to **int32** |  | [optional] 
**Response** | Pointer to **string** |  | [optional] 
**WindowSeconds** | Pointer to **int32** |  | [optional] 
**Default** | Pointer to [**AdminAgentStopsRulesResponseDataItemDefault**](AdminAgentStopsRulesResponseDataItemDefault.md) |  | [optional] 
**Bounds** | Pointer to [**AdminAgentStopsRulesResponseDataItemBounds**](AdminAgentStopsRulesResponseDataItemBounds.md) |  | [optional] 

## Methods

### NewAdminAgentStopsRulesResponseDataItem

`func NewAdminAgentStopsRulesResponseDataItem() *AdminAgentStopsRulesResponseDataItem`

NewAdminAgentStopsRulesResponseDataItem instantiates a new AdminAgentStopsRulesResponseDataItem object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminAgentStopsRulesResponseDataItemWithDefaults

`func NewAdminAgentStopsRulesResponseDataItemWithDefaults() *AdminAgentStopsRulesResponseDataItem`

NewAdminAgentStopsRulesResponseDataItemWithDefaults instantiates a new AdminAgentStopsRulesResponseDataItem object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetName

`func (o *AdminAgentStopsRulesResponseDataItem) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *AdminAgentStopsRulesResponseDataItem) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *AdminAgentStopsRulesResponseDataItem) SetName(v string)`

SetName sets Name field to given value.

### HasName

`func (o *AdminAgentStopsRulesResponseDataItem) HasName() bool`

HasName returns a boolean if a field has been set.

### GetLabel

`func (o *AdminAgentStopsRulesResponseDataItem) GetLabel() string`

GetLabel returns the Label field if non-nil, zero value otherwise.

### GetLabelOk

`func (o *AdminAgentStopsRulesResponseDataItem) GetLabelOk() (*string, bool)`

GetLabelOk returns a tuple with the Label field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetLabel

`func (o *AdminAgentStopsRulesResponseDataItem) SetLabel(v string)`

SetLabel sets Label field to given value.

### HasLabel

`func (o *AdminAgentStopsRulesResponseDataItem) HasLabel() bool`

HasLabel returns a boolean if a field has been set.

### GetDescription

`func (o *AdminAgentStopsRulesResponseDataItem) GetDescription() string`

GetDescription returns the Description field if non-nil, zero value otherwise.

### GetDescriptionOk

`func (o *AdminAgentStopsRulesResponseDataItem) GetDescriptionOk() (*string, bool)`

GetDescriptionOk returns a tuple with the Description field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDescription

`func (o *AdminAgentStopsRulesResponseDataItem) SetDescription(v string)`

SetDescription sets Description field to given value.

### HasDescription

`func (o *AdminAgentStopsRulesResponseDataItem) HasDescription() bool`

HasDescription returns a boolean if a field has been set.

### GetEnabled

`func (o *AdminAgentStopsRulesResponseDataItem) GetEnabled() bool`

GetEnabled returns the Enabled field if non-nil, zero value otherwise.

### GetEnabledOk

`func (o *AdminAgentStopsRulesResponseDataItem) GetEnabledOk() (*bool, bool)`

GetEnabledOk returns a tuple with the Enabled field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEnabled

`func (o *AdminAgentStopsRulesResponseDataItem) SetEnabled(v bool)`

SetEnabled sets Enabled field to given value.

### HasEnabled

`func (o *AdminAgentStopsRulesResponseDataItem) HasEnabled() bool`

HasEnabled returns a boolean if a field has been set.

### GetThreshold

`func (o *AdminAgentStopsRulesResponseDataItem) GetThreshold() int32`

GetThreshold returns the Threshold field if non-nil, zero value otherwise.

### GetThresholdOk

`func (o *AdminAgentStopsRulesResponseDataItem) GetThresholdOk() (*int32, bool)`

GetThresholdOk returns a tuple with the Threshold field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetThreshold

`func (o *AdminAgentStopsRulesResponseDataItem) SetThreshold(v int32)`

SetThreshold sets Threshold field to given value.

### HasThreshold

`func (o *AdminAgentStopsRulesResponseDataItem) HasThreshold() bool`

HasThreshold returns a boolean if a field has been set.

### GetResponse

`func (o *AdminAgentStopsRulesResponseDataItem) GetResponse() string`

GetResponse returns the Response field if non-nil, zero value otherwise.

### GetResponseOk

`func (o *AdminAgentStopsRulesResponseDataItem) GetResponseOk() (*string, bool)`

GetResponseOk returns a tuple with the Response field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetResponse

`func (o *AdminAgentStopsRulesResponseDataItem) SetResponse(v string)`

SetResponse sets Response field to given value.

### HasResponse

`func (o *AdminAgentStopsRulesResponseDataItem) HasResponse() bool`

HasResponse returns a boolean if a field has been set.

### GetWindowSeconds

`func (o *AdminAgentStopsRulesResponseDataItem) GetWindowSeconds() int32`

GetWindowSeconds returns the WindowSeconds field if non-nil, zero value otherwise.

### GetWindowSecondsOk

`func (o *AdminAgentStopsRulesResponseDataItem) GetWindowSecondsOk() (*int32, bool)`

GetWindowSecondsOk returns a tuple with the WindowSeconds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetWindowSeconds

`func (o *AdminAgentStopsRulesResponseDataItem) SetWindowSeconds(v int32)`

SetWindowSeconds sets WindowSeconds field to given value.

### HasWindowSeconds

`func (o *AdminAgentStopsRulesResponseDataItem) HasWindowSeconds() bool`

HasWindowSeconds returns a boolean if a field has been set.

### GetDefault

`func (o *AdminAgentStopsRulesResponseDataItem) GetDefault() AdminAgentStopsRulesResponseDataItemDefault`

GetDefault returns the Default field if non-nil, zero value otherwise.

### GetDefaultOk

`func (o *AdminAgentStopsRulesResponseDataItem) GetDefaultOk() (*AdminAgentStopsRulesResponseDataItemDefault, bool)`

GetDefaultOk returns a tuple with the Default field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDefault

`func (o *AdminAgentStopsRulesResponseDataItem) SetDefault(v AdminAgentStopsRulesResponseDataItemDefault)`

SetDefault sets Default field to given value.

### HasDefault

`func (o *AdminAgentStopsRulesResponseDataItem) HasDefault() bool`

HasDefault returns a boolean if a field has been set.

### GetBounds

`func (o *AdminAgentStopsRulesResponseDataItem) GetBounds() AdminAgentStopsRulesResponseDataItemBounds`

GetBounds returns the Bounds field if non-nil, zero value otherwise.

### GetBoundsOk

`func (o *AdminAgentStopsRulesResponseDataItem) GetBoundsOk() (*AdminAgentStopsRulesResponseDataItemBounds, bool)`

GetBoundsOk returns a tuple with the Bounds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetBounds

`func (o *AdminAgentStopsRulesResponseDataItem) SetBounds(v AdminAgentStopsRulesResponseDataItemBounds)`

SetBounds sets Bounds field to given value.

### HasBounds

`func (o *AdminAgentStopsRulesResponseDataItem) HasBounds() bool`

HasBounds returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


