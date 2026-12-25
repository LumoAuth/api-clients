# AdminAgentStopsListResponseDataItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | Pointer to **int32** |  | [optional] 
**AgentId** | Pointer to **string** |  | [optional] 
**AgentName** | Pointer to **string** |  | [optional] 
**StoppedAt** | Pointer to **time.Time** |  | [optional] 
**StatusAfter** | Pointer to **string** |  | [optional] 
**Cause** | Pointer to **string** |  | [optional] 
**Rule** | Pointer to **NullableString** |  | [optional] 
**ResumedAt** | Pointer to **NullableTime** |  | [optional] 
**LatestTokenExpiry** | Pointer to **NullableTime** |  | [optional] 

## Methods

### NewAdminAgentStopsListResponseDataItem

`func NewAdminAgentStopsListResponseDataItem() *AdminAgentStopsListResponseDataItem`

NewAdminAgentStopsListResponseDataItem instantiates a new AdminAgentStopsListResponseDataItem object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminAgentStopsListResponseDataItemWithDefaults

`func NewAdminAgentStopsListResponseDataItemWithDefaults() *AdminAgentStopsListResponseDataItem`

NewAdminAgentStopsListResponseDataItemWithDefaults instantiates a new AdminAgentStopsListResponseDataItem object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetId

`func (o *AdminAgentStopsListResponseDataItem) GetId() int32`

GetId returns the Id field if non-nil, zero value otherwise.

### GetIdOk

`func (o *AdminAgentStopsListResponseDataItem) GetIdOk() (*int32, bool)`

GetIdOk returns a tuple with the Id field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetId

`func (o *AdminAgentStopsListResponseDataItem) SetId(v int32)`

SetId sets Id field to given value.

### HasId

`func (o *AdminAgentStopsListResponseDataItem) HasId() bool`

HasId returns a boolean if a field has been set.

### GetAgentId

`func (o *AdminAgentStopsListResponseDataItem) GetAgentId() string`

GetAgentId returns the AgentId field if non-nil, zero value otherwise.

### GetAgentIdOk

`func (o *AdminAgentStopsListResponseDataItem) GetAgentIdOk() (*string, bool)`

GetAgentIdOk returns a tuple with the AgentId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAgentId

`func (o *AdminAgentStopsListResponseDataItem) SetAgentId(v string)`

SetAgentId sets AgentId field to given value.

### HasAgentId

`func (o *AdminAgentStopsListResponseDataItem) HasAgentId() bool`

HasAgentId returns a boolean if a field has been set.

### GetAgentName

`func (o *AdminAgentStopsListResponseDataItem) GetAgentName() string`

GetAgentName returns the AgentName field if non-nil, zero value otherwise.

### GetAgentNameOk

`func (o *AdminAgentStopsListResponseDataItem) GetAgentNameOk() (*string, bool)`

GetAgentNameOk returns a tuple with the AgentName field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAgentName

`func (o *AdminAgentStopsListResponseDataItem) SetAgentName(v string)`

SetAgentName sets AgentName field to given value.

### HasAgentName

`func (o *AdminAgentStopsListResponseDataItem) HasAgentName() bool`

HasAgentName returns a boolean if a field has been set.

### GetStoppedAt

`func (o *AdminAgentStopsListResponseDataItem) GetStoppedAt() time.Time`

GetStoppedAt returns the StoppedAt field if non-nil, zero value otherwise.

### GetStoppedAtOk

`func (o *AdminAgentStopsListResponseDataItem) GetStoppedAtOk() (*time.Time, bool)`

GetStoppedAtOk returns a tuple with the StoppedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetStoppedAt

`func (o *AdminAgentStopsListResponseDataItem) SetStoppedAt(v time.Time)`

SetStoppedAt sets StoppedAt field to given value.

### HasStoppedAt

`func (o *AdminAgentStopsListResponseDataItem) HasStoppedAt() bool`

HasStoppedAt returns a boolean if a field has been set.

### GetStatusAfter

`func (o *AdminAgentStopsListResponseDataItem) GetStatusAfter() string`

GetStatusAfter returns the StatusAfter field if non-nil, zero value otherwise.

### GetStatusAfterOk

`func (o *AdminAgentStopsListResponseDataItem) GetStatusAfterOk() (*string, bool)`

GetStatusAfterOk returns a tuple with the StatusAfter field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetStatusAfter

`func (o *AdminAgentStopsListResponseDataItem) SetStatusAfter(v string)`

SetStatusAfter sets StatusAfter field to given value.

### HasStatusAfter

`func (o *AdminAgentStopsListResponseDataItem) HasStatusAfter() bool`

HasStatusAfter returns a boolean if a field has been set.

### GetCause

`func (o *AdminAgentStopsListResponseDataItem) GetCause() string`

GetCause returns the Cause field if non-nil, zero value otherwise.

### GetCauseOk

`func (o *AdminAgentStopsListResponseDataItem) GetCauseOk() (*string, bool)`

GetCauseOk returns a tuple with the Cause field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCause

`func (o *AdminAgentStopsListResponseDataItem) SetCause(v string)`

SetCause sets Cause field to given value.

### HasCause

`func (o *AdminAgentStopsListResponseDataItem) HasCause() bool`

HasCause returns a boolean if a field has been set.

### GetRule

`func (o *AdminAgentStopsListResponseDataItem) GetRule() string`

GetRule returns the Rule field if non-nil, zero value otherwise.

### GetRuleOk

`func (o *AdminAgentStopsListResponseDataItem) GetRuleOk() (*string, bool)`

GetRuleOk returns a tuple with the Rule field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRule

`func (o *AdminAgentStopsListResponseDataItem) SetRule(v string)`

SetRule sets Rule field to given value.

### HasRule

`func (o *AdminAgentStopsListResponseDataItem) HasRule() bool`

HasRule returns a boolean if a field has been set.

### SetRuleNil

`func (o *AdminAgentStopsListResponseDataItem) SetRuleNil(b bool)`

 SetRuleNil sets the value for Rule to be an explicit nil

### UnsetRule
`func (o *AdminAgentStopsListResponseDataItem) UnsetRule()`

UnsetRule ensures that no value is present for Rule, not even an explicit nil
### GetResumedAt

`func (o *AdminAgentStopsListResponseDataItem) GetResumedAt() time.Time`

GetResumedAt returns the ResumedAt field if non-nil, zero value otherwise.

### GetResumedAtOk

`func (o *AdminAgentStopsListResponseDataItem) GetResumedAtOk() (*time.Time, bool)`

GetResumedAtOk returns a tuple with the ResumedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetResumedAt

`func (o *AdminAgentStopsListResponseDataItem) SetResumedAt(v time.Time)`

SetResumedAt sets ResumedAt field to given value.

### HasResumedAt

`func (o *AdminAgentStopsListResponseDataItem) HasResumedAt() bool`

HasResumedAt returns a boolean if a field has been set.

### SetResumedAtNil

`func (o *AdminAgentStopsListResponseDataItem) SetResumedAtNil(b bool)`

 SetResumedAtNil sets the value for ResumedAt to be an explicit nil

### UnsetResumedAt
`func (o *AdminAgentStopsListResponseDataItem) UnsetResumedAt()`

UnsetResumedAt ensures that no value is present for ResumedAt, not even an explicit nil
### GetLatestTokenExpiry

`func (o *AdminAgentStopsListResponseDataItem) GetLatestTokenExpiry() time.Time`

GetLatestTokenExpiry returns the LatestTokenExpiry field if non-nil, zero value otherwise.

### GetLatestTokenExpiryOk

`func (o *AdminAgentStopsListResponseDataItem) GetLatestTokenExpiryOk() (*time.Time, bool)`

GetLatestTokenExpiryOk returns a tuple with the LatestTokenExpiry field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetLatestTokenExpiry

`func (o *AdminAgentStopsListResponseDataItem) SetLatestTokenExpiry(v time.Time)`

SetLatestTokenExpiry sets LatestTokenExpiry field to given value.

### HasLatestTokenExpiry

`func (o *AdminAgentStopsListResponseDataItem) HasLatestTokenExpiry() bool`

HasLatestTokenExpiry returns a boolean if a field has been set.

### SetLatestTokenExpiryNil

`func (o *AdminAgentStopsListResponseDataItem) SetLatestTokenExpiryNil(b bool)`

 SetLatestTokenExpiryNil sets the value for LatestTokenExpiry to be an explicit nil

### UnsetLatestTokenExpiry
`func (o *AdminAgentStopsListResponseDataItem) UnsetLatestTokenExpiry()`

UnsetLatestTokenExpiry ensures that no value is present for LatestTokenExpiry, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


