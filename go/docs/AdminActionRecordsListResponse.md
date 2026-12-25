# AdminActionRecordsListResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Data** | Pointer to [**[]ActionRecord**](ActionRecord.md) |  | [optional] 
**NextBefore** | Pointer to **NullableInt32** | Pass as &#x60;before&#x60; for the next older page; null on the last page. | [optional] 
**Waiting** | Pointer to **int32** | Records of the organization that are stored and do not have their position in the chain yet. They are not in &#x60;data&#x60;. Normally 0: a record waits only when the chain was busy at its decision, and then for a moment. | [optional] 
**ResourceType** | Pointer to **string** |  | [optional] 

## Methods

### NewAdminActionRecordsListResponse

`func NewAdminActionRecordsListResponse() *AdminActionRecordsListResponse`

NewAdminActionRecordsListResponse instantiates a new AdminActionRecordsListResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminActionRecordsListResponseWithDefaults

`func NewAdminActionRecordsListResponseWithDefaults() *AdminActionRecordsListResponse`

NewAdminActionRecordsListResponseWithDefaults instantiates a new AdminActionRecordsListResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetData

`func (o *AdminActionRecordsListResponse) GetData() []ActionRecord`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *AdminActionRecordsListResponse) GetDataOk() (*[]ActionRecord, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *AdminActionRecordsListResponse) SetData(v []ActionRecord)`

SetData sets Data field to given value.

### HasData

`func (o *AdminActionRecordsListResponse) HasData() bool`

HasData returns a boolean if a field has been set.

### GetNextBefore

`func (o *AdminActionRecordsListResponse) GetNextBefore() int32`

GetNextBefore returns the NextBefore field if non-nil, zero value otherwise.

### GetNextBeforeOk

`func (o *AdminActionRecordsListResponse) GetNextBeforeOk() (*int32, bool)`

GetNextBeforeOk returns a tuple with the NextBefore field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetNextBefore

`func (o *AdminActionRecordsListResponse) SetNextBefore(v int32)`

SetNextBefore sets NextBefore field to given value.

### HasNextBefore

`func (o *AdminActionRecordsListResponse) HasNextBefore() bool`

HasNextBefore returns a boolean if a field has been set.

### SetNextBeforeNil

`func (o *AdminActionRecordsListResponse) SetNextBeforeNil(b bool)`

 SetNextBeforeNil sets the value for NextBefore to be an explicit nil

### UnsetNextBefore
`func (o *AdminActionRecordsListResponse) UnsetNextBefore()`

UnsetNextBefore ensures that no value is present for NextBefore, not even an explicit nil
### GetWaiting

`func (o *AdminActionRecordsListResponse) GetWaiting() int32`

GetWaiting returns the Waiting field if non-nil, zero value otherwise.

### GetWaitingOk

`func (o *AdminActionRecordsListResponse) GetWaitingOk() (*int32, bool)`

GetWaitingOk returns a tuple with the Waiting field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetWaiting

`func (o *AdminActionRecordsListResponse) SetWaiting(v int32)`

SetWaiting sets Waiting field to given value.

### HasWaiting

`func (o *AdminActionRecordsListResponse) HasWaiting() bool`

HasWaiting returns a boolean if a field has been set.

### GetResourceType

`func (o *AdminActionRecordsListResponse) GetResourceType() string`

GetResourceType returns the ResourceType field if non-nil, zero value otherwise.

### GetResourceTypeOk

`func (o *AdminActionRecordsListResponse) GetResourceTypeOk() (*string, bool)`

GetResourceTypeOk returns a tuple with the ResourceType field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetResourceType

`func (o *AdminActionRecordsListResponse) SetResourceType(v string)`

SetResourceType sets ResourceType field to given value.

### HasResourceType

`func (o *AdminActionRecordsListResponse) HasResourceType() bool`

HasResourceType returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


