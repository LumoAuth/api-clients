# AdminAgentStopsKillSwitchTestLastResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**At** | Pointer to **time.Time** |  | [optional] 
**Passed** | Pointer to **bool** |  | [optional] 
**StopMs** | Pointer to **NullableInt32** | How long the stop took. | [optional] 
**By** | Pointer to **NullableString** | The user who ran it. | [optional] 

## Methods

### NewAdminAgentStopsKillSwitchTestLastResponseData

`func NewAdminAgentStopsKillSwitchTestLastResponseData() *AdminAgentStopsKillSwitchTestLastResponseData`

NewAdminAgentStopsKillSwitchTestLastResponseData instantiates a new AdminAgentStopsKillSwitchTestLastResponseData object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminAgentStopsKillSwitchTestLastResponseDataWithDefaults

`func NewAdminAgentStopsKillSwitchTestLastResponseDataWithDefaults() *AdminAgentStopsKillSwitchTestLastResponseData`

NewAdminAgentStopsKillSwitchTestLastResponseDataWithDefaults instantiates a new AdminAgentStopsKillSwitchTestLastResponseData object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetAt

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) GetAt() time.Time`

GetAt returns the At field if non-nil, zero value otherwise.

### GetAtOk

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) GetAtOk() (*time.Time, bool)`

GetAtOk returns a tuple with the At field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAt

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) SetAt(v time.Time)`

SetAt sets At field to given value.

### HasAt

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) HasAt() bool`

HasAt returns a boolean if a field has been set.

### GetPassed

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) GetPassed() bool`

GetPassed returns the Passed field if non-nil, zero value otherwise.

### GetPassedOk

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) GetPassedOk() (*bool, bool)`

GetPassedOk returns a tuple with the Passed field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPassed

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) SetPassed(v bool)`

SetPassed sets Passed field to given value.

### HasPassed

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) HasPassed() bool`

HasPassed returns a boolean if a field has been set.

### GetStopMs

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) GetStopMs() int32`

GetStopMs returns the StopMs field if non-nil, zero value otherwise.

### GetStopMsOk

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) GetStopMsOk() (*int32, bool)`

GetStopMsOk returns a tuple with the StopMs field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetStopMs

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) SetStopMs(v int32)`

SetStopMs sets StopMs field to given value.

### HasStopMs

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) HasStopMs() bool`

HasStopMs returns a boolean if a field has been set.

### SetStopMsNil

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) SetStopMsNil(b bool)`

 SetStopMsNil sets the value for StopMs to be an explicit nil

### UnsetStopMs
`func (o *AdminAgentStopsKillSwitchTestLastResponseData) UnsetStopMs()`

UnsetStopMs ensures that no value is present for StopMs, not even an explicit nil
### GetBy

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) GetBy() string`

GetBy returns the By field if non-nil, zero value otherwise.

### GetByOk

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) GetByOk() (*string, bool)`

GetByOk returns a tuple with the By field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetBy

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) SetBy(v string)`

SetBy sets By field to given value.

### HasBy

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) HasBy() bool`

HasBy returns a boolean if a field has been set.

### SetByNil

`func (o *AdminAgentStopsKillSwitchTestLastResponseData) SetByNil(b bool)`

 SetByNil sets the value for By to be an explicit nil

### UnsetBy
`func (o *AdminAgentStopsKillSwitchTestLastResponseData) UnsetBy()`

UnsetBy ensures that no value is present for By, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


