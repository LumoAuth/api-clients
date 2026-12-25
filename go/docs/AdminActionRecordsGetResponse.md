# AdminActionRecordsGetResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Data** | Pointer to [**ActionRecord**](ActionRecord.md) |  | [optional] 
**Related** | Pointer to [**[]ActionRecord**](ActionRecord.md) |  | [optional] 

## Methods

### NewAdminActionRecordsGetResponse

`func NewAdminActionRecordsGetResponse() *AdminActionRecordsGetResponse`

NewAdminActionRecordsGetResponse instantiates a new AdminActionRecordsGetResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminActionRecordsGetResponseWithDefaults

`func NewAdminActionRecordsGetResponseWithDefaults() *AdminActionRecordsGetResponse`

NewAdminActionRecordsGetResponseWithDefaults instantiates a new AdminActionRecordsGetResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetData

`func (o *AdminActionRecordsGetResponse) GetData() ActionRecord`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *AdminActionRecordsGetResponse) GetDataOk() (*ActionRecord, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *AdminActionRecordsGetResponse) SetData(v ActionRecord)`

SetData sets Data field to given value.

### HasData

`func (o *AdminActionRecordsGetResponse) HasData() bool`

HasData returns a boolean if a field has been set.

### GetRelated

`func (o *AdminActionRecordsGetResponse) GetRelated() []ActionRecord`

GetRelated returns the Related field if non-nil, zero value otherwise.

### GetRelatedOk

`func (o *AdminActionRecordsGetResponse) GetRelatedOk() (*[]ActionRecord, bool)`

GetRelatedOk returns a tuple with the Related field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRelated

`func (o *AdminActionRecordsGetResponse) SetRelated(v []ActionRecord)`

SetRelated sets Related field to given value.

### HasRelated

`func (o *AdminActionRecordsGetResponse) HasRelated() bool`

HasRelated returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


