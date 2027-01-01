# GetAttentionSummaryResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Score** | Pointer to **NullableInt32** |  | [optional] 
**Raise** | Pointer to [**[]GetAttentionSummaryResponseDataRaiseItem**](GetAttentionSummaryResponseDataRaiseItem.md) |  | [optional] 
**ClearWeeks** | Pointer to **int32** |  | [optional] 
**Open** | Pointer to [**GetAttentionSummaryResponseDataOpen**](GetAttentionSummaryResponseDataOpen.md) |  | [optional] 
**LastCheckedAt** | Pointer to **NullableTime** |  | [optional] 
**Checks** | Pointer to **[]string** | What LumoAuth checks for this caller | [optional] 
**PortalUrl** | Pointer to **string** |  | [optional] 
**GeneratedAt** | Pointer to **time.Time** |  | [optional] 

## Methods

### NewGetAttentionSummaryResponseData

`func NewGetAttentionSummaryResponseData() *GetAttentionSummaryResponseData`

NewGetAttentionSummaryResponseData instantiates a new GetAttentionSummaryResponseData object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewGetAttentionSummaryResponseDataWithDefaults

`func NewGetAttentionSummaryResponseDataWithDefaults() *GetAttentionSummaryResponseData`

NewGetAttentionSummaryResponseDataWithDefaults instantiates a new GetAttentionSummaryResponseData object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetScore

`func (o *GetAttentionSummaryResponseData) GetScore() int32`

GetScore returns the Score field if non-nil, zero value otherwise.

### GetScoreOk

`func (o *GetAttentionSummaryResponseData) GetScoreOk() (*int32, bool)`

GetScoreOk returns a tuple with the Score field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetScore

`func (o *GetAttentionSummaryResponseData) SetScore(v int32)`

SetScore sets Score field to given value.

### HasScore

`func (o *GetAttentionSummaryResponseData) HasScore() bool`

HasScore returns a boolean if a field has been set.

### SetScoreNil

`func (o *GetAttentionSummaryResponseData) SetScoreNil(b bool)`

 SetScoreNil sets the value for Score to be an explicit nil

### UnsetScore
`func (o *GetAttentionSummaryResponseData) UnsetScore()`

UnsetScore ensures that no value is present for Score, not even an explicit nil
### GetRaise

`func (o *GetAttentionSummaryResponseData) GetRaise() []GetAttentionSummaryResponseDataRaiseItem`

GetRaise returns the Raise field if non-nil, zero value otherwise.

### GetRaiseOk

`func (o *GetAttentionSummaryResponseData) GetRaiseOk() (*[]GetAttentionSummaryResponseDataRaiseItem, bool)`

GetRaiseOk returns a tuple with the Raise field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRaise

`func (o *GetAttentionSummaryResponseData) SetRaise(v []GetAttentionSummaryResponseDataRaiseItem)`

SetRaise sets Raise field to given value.

### HasRaise

`func (o *GetAttentionSummaryResponseData) HasRaise() bool`

HasRaise returns a boolean if a field has been set.

### GetClearWeeks

`func (o *GetAttentionSummaryResponseData) GetClearWeeks() int32`

GetClearWeeks returns the ClearWeeks field if non-nil, zero value otherwise.

### GetClearWeeksOk

`func (o *GetAttentionSummaryResponseData) GetClearWeeksOk() (*int32, bool)`

GetClearWeeksOk returns a tuple with the ClearWeeks field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetClearWeeks

`func (o *GetAttentionSummaryResponseData) SetClearWeeks(v int32)`

SetClearWeeks sets ClearWeeks field to given value.

### HasClearWeeks

`func (o *GetAttentionSummaryResponseData) HasClearWeeks() bool`

HasClearWeeks returns a boolean if a field has been set.

### GetOpen

`func (o *GetAttentionSummaryResponseData) GetOpen() GetAttentionSummaryResponseDataOpen`

GetOpen returns the Open field if non-nil, zero value otherwise.

### GetOpenOk

`func (o *GetAttentionSummaryResponseData) GetOpenOk() (*GetAttentionSummaryResponseDataOpen, bool)`

GetOpenOk returns a tuple with the Open field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetOpen

`func (o *GetAttentionSummaryResponseData) SetOpen(v GetAttentionSummaryResponseDataOpen)`

SetOpen sets Open field to given value.

### HasOpen

`func (o *GetAttentionSummaryResponseData) HasOpen() bool`

HasOpen returns a boolean if a field has been set.

### GetLastCheckedAt

`func (o *GetAttentionSummaryResponseData) GetLastCheckedAt() time.Time`

GetLastCheckedAt returns the LastCheckedAt field if non-nil, zero value otherwise.

### GetLastCheckedAtOk

`func (o *GetAttentionSummaryResponseData) GetLastCheckedAtOk() (*time.Time, bool)`

GetLastCheckedAtOk returns a tuple with the LastCheckedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetLastCheckedAt

`func (o *GetAttentionSummaryResponseData) SetLastCheckedAt(v time.Time)`

SetLastCheckedAt sets LastCheckedAt field to given value.

### HasLastCheckedAt

`func (o *GetAttentionSummaryResponseData) HasLastCheckedAt() bool`

HasLastCheckedAt returns a boolean if a field has been set.

### SetLastCheckedAtNil

`func (o *GetAttentionSummaryResponseData) SetLastCheckedAtNil(b bool)`

 SetLastCheckedAtNil sets the value for LastCheckedAt to be an explicit nil

### UnsetLastCheckedAt
`func (o *GetAttentionSummaryResponseData) UnsetLastCheckedAt()`

UnsetLastCheckedAt ensures that no value is present for LastCheckedAt, not even an explicit nil
### GetChecks

`func (o *GetAttentionSummaryResponseData) GetChecks() []string`

GetChecks returns the Checks field if non-nil, zero value otherwise.

### GetChecksOk

`func (o *GetAttentionSummaryResponseData) GetChecksOk() (*[]string, bool)`

GetChecksOk returns a tuple with the Checks field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetChecks

`func (o *GetAttentionSummaryResponseData) SetChecks(v []string)`

SetChecks sets Checks field to given value.

### HasChecks

`func (o *GetAttentionSummaryResponseData) HasChecks() bool`

HasChecks returns a boolean if a field has been set.

### GetPortalUrl

`func (o *GetAttentionSummaryResponseData) GetPortalUrl() string`

GetPortalUrl returns the PortalUrl field if non-nil, zero value otherwise.

### GetPortalUrlOk

`func (o *GetAttentionSummaryResponseData) GetPortalUrlOk() (*string, bool)`

GetPortalUrlOk returns a tuple with the PortalUrl field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPortalUrl

`func (o *GetAttentionSummaryResponseData) SetPortalUrl(v string)`

SetPortalUrl sets PortalUrl field to given value.

### HasPortalUrl

`func (o *GetAttentionSummaryResponseData) HasPortalUrl() bool`

HasPortalUrl returns a boolean if a field has been set.

### GetGeneratedAt

`func (o *GetAttentionSummaryResponseData) GetGeneratedAt() time.Time`

GetGeneratedAt returns the GeneratedAt field if non-nil, zero value otherwise.

### GetGeneratedAtOk

`func (o *GetAttentionSummaryResponseData) GetGeneratedAtOk() (*time.Time, bool)`

GetGeneratedAtOk returns a tuple with the GeneratedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetGeneratedAt

`func (o *GetAttentionSummaryResponseData) SetGeneratedAt(v time.Time)`

SetGeneratedAt sets GeneratedAt field to given value.

### HasGeneratedAt

`func (o *GetAttentionSummaryResponseData) HasGeneratedAt() bool`

HasGeneratedAt returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


