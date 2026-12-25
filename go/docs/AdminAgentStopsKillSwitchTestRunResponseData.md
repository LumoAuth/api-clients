# AdminAgentStopsKillSwitchTestRunResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Passed** | Pointer to **bool** |  | [optional] 
**At** | Pointer to **time.Time** |  | [optional] 
**StopMs** | Pointer to **NullableInt32** |  | [optional] 
**StopId** | Pointer to **NullableInt32** | The stop of the test agent; its containment report is at /agent-stops/{stopId}. | [optional] 
**Steps** | Pointer to [**[]AdminAgentStopsKillSwitchTestRunResponseDataStepsItem**](AdminAgentStopsKillSwitchTestRunResponseDataStepsItem.md) |  | [optional] 

## Methods

### NewAdminAgentStopsKillSwitchTestRunResponseData

`func NewAdminAgentStopsKillSwitchTestRunResponseData() *AdminAgentStopsKillSwitchTestRunResponseData`

NewAdminAgentStopsKillSwitchTestRunResponseData instantiates a new AdminAgentStopsKillSwitchTestRunResponseData object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminAgentStopsKillSwitchTestRunResponseDataWithDefaults

`func NewAdminAgentStopsKillSwitchTestRunResponseDataWithDefaults() *AdminAgentStopsKillSwitchTestRunResponseData`

NewAdminAgentStopsKillSwitchTestRunResponseDataWithDefaults instantiates a new AdminAgentStopsKillSwitchTestRunResponseData object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetPassed

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) GetPassed() bool`

GetPassed returns the Passed field if non-nil, zero value otherwise.

### GetPassedOk

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) GetPassedOk() (*bool, bool)`

GetPassedOk returns a tuple with the Passed field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPassed

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) SetPassed(v bool)`

SetPassed sets Passed field to given value.

### HasPassed

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) HasPassed() bool`

HasPassed returns a boolean if a field has been set.

### GetAt

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) GetAt() time.Time`

GetAt returns the At field if non-nil, zero value otherwise.

### GetAtOk

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) GetAtOk() (*time.Time, bool)`

GetAtOk returns a tuple with the At field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAt

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) SetAt(v time.Time)`

SetAt sets At field to given value.

### HasAt

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) HasAt() bool`

HasAt returns a boolean if a field has been set.

### GetStopMs

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) GetStopMs() int32`

GetStopMs returns the StopMs field if non-nil, zero value otherwise.

### GetStopMsOk

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) GetStopMsOk() (*int32, bool)`

GetStopMsOk returns a tuple with the StopMs field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetStopMs

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) SetStopMs(v int32)`

SetStopMs sets StopMs field to given value.

### HasStopMs

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) HasStopMs() bool`

HasStopMs returns a boolean if a field has been set.

### SetStopMsNil

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) SetStopMsNil(b bool)`

 SetStopMsNil sets the value for StopMs to be an explicit nil

### UnsetStopMs
`func (o *AdminAgentStopsKillSwitchTestRunResponseData) UnsetStopMs()`

UnsetStopMs ensures that no value is present for StopMs, not even an explicit nil
### GetStopId

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) GetStopId() int32`

GetStopId returns the StopId field if non-nil, zero value otherwise.

### GetStopIdOk

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) GetStopIdOk() (*int32, bool)`

GetStopIdOk returns a tuple with the StopId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetStopId

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) SetStopId(v int32)`

SetStopId sets StopId field to given value.

### HasStopId

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) HasStopId() bool`

HasStopId returns a boolean if a field has been set.

### SetStopIdNil

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) SetStopIdNil(b bool)`

 SetStopIdNil sets the value for StopId to be an explicit nil

### UnsetStopId
`func (o *AdminAgentStopsKillSwitchTestRunResponseData) UnsetStopId()`

UnsetStopId ensures that no value is present for StopId, not even an explicit nil
### GetSteps

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) GetSteps() []AdminAgentStopsKillSwitchTestRunResponseDataStepsItem`

GetSteps returns the Steps field if non-nil, zero value otherwise.

### GetStepsOk

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) GetStepsOk() (*[]AdminAgentStopsKillSwitchTestRunResponseDataStepsItem, bool)`

GetStepsOk returns a tuple with the Steps field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSteps

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) SetSteps(v []AdminAgentStopsKillSwitchTestRunResponseDataStepsItem)`

SetSteps sets Steps field to given value.

### HasSteps

`func (o *AdminAgentStopsKillSwitchTestRunResponseData) HasSteps() bool`

HasSteps returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


